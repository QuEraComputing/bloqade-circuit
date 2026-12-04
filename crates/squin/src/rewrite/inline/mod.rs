//! Replace each call of a stage by a copy of the graph of its callee.
//!
//! The address analysis and ppvm give each qubit one fixed index for each
//! statement. Two calls of one kernel would then share the qubits of its
//! allocations, so these passes need a kernel without calls. The pass first
//! checks every call. Then a Kirin `Rewriter` copies each node of the callee
//! graph into the graph of the call, with the callee ports read as the call
//! arguments, and erases the call.

mod check;

use kirin::prelude::*;

use crate::ir::Program;
use crate::ir::{Language, Squin, SquinStage, query};

/// Tell why the inline pass stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum InlineError {
    #[error("The program has no stage @{0}.")]
    UnknownStage(String),
    #[error("A call runs {0}, which is no kernel of the stage.")]
    UnknownCallee(String),
    #[error(transparent)]
    AmbiguousCallee(#[from] crate::ir::query::AmbiguousCallee),
    #[error("The kernel {0} reaches itself through its calls, so its copy never ends.")]
    Recursion(String),
    #[error("A call of {callee} passes or takes {found} values where the callee has {expected}.")]
    Arity {
        callee: String,
        expected: usize,
        found: usize,
    },
    #[error("A graph has a cycle, so its nodes have no order to run in.")]
    Cycle,
    #[error(transparent)]
    Rewrite(#[from] RewriteError),
    #[error(transparent)]
    Pass(#[from] StagePassError),
}

/// Inline every call of the stage `stage`, and return the number of calls that the pass replaced.
///
/// The pass checks every call before its first edit, so a bad call leaves
/// the program unchanged. A call that the copy of a callee brings in is
/// inlined too, until no call is left.
pub fn inline(program: &mut Program, stage: &str) -> Result<usize, InlineError> {
    let unknown = || InlineError::UnknownStage(stage.to_string());
    let id = program.stage_by_name(stage).ok_or_else(unknown)?;
    let Some(SquinStage::Kernel(info)) = program.stage(id) else {
        return Err(unknown());
    };
    let functions = query::named_functions(program, info);
    check::calls(info, &functions)?;
    let count = program.run_pass::<Squin, _, _, _>(id, |rewriter| expand(rewriter, &functions))?;
    Ok(count)
}

/// Inline calls until the stage holds none, and return their number.
fn expand(
    rewriter: &mut Rewriter<'_, Squin>,
    functions: &query::NamedFunctions,
) -> Result<usize, InlineError> {
    let mut count = 0;
    while let Some((call, graph)) = next_call(rewriter.stage()) {
        replace(rewriter, functions, call, graph)?;
        count += 1;
    }
    Ok(count)
}

/// Return the first call in a live kernel of `stage`, with the graph that holds it.
fn next_call(stage: &StageInfo<Squin>) -> Option<(Statement, DiGraph)> {
    let roots = stage.staged_function_arena().iter().flat_map(|staged| {
        let live = query::live(staged).into_iter();
        live.filter_map(|spec| query::kernel_graph(stage, *spec.definition()))
    });
    let graphs: Vec<DiGraph> = roots
        .flat_map(|root| query::nested_graphs(stage, root))
        .collect();
    graphs.into_iter().find_map(|graph| {
        let mut nodes = graph.expect_info(stage).nodes();
        let call = nodes.find(|node| node.definition(stage).call().is_some())?;
        Some((call, graph))
    })
}

/// Copy the callee graph of `call` into `graph`, move the uses of each call result to its copy, and erase the call.
fn replace(
    rewriter: &mut Rewriter<'_, Squin>,
    functions: &query::NamedFunctions,
    call: Statement,
    graph: DiGraph,
) -> Result<(), InlineError> {
    let stage = rewriter.stage();
    let Some(target) = call.definition(stage).call() else {
        return Ok(());
    };
    let unnamed = || InlineError::UnknownCallee("a call that names no function".into());
    let callee = query::callee(stage, target).ok_or_else(unnamed)?;
    let Some((_, body)) = query::resolve_kernel(stage, functions, &callee)? else {
        return Err(InlineError::UnknownCallee(format!("@{callee}")));
    };
    let arguments: Vec<SSAValue> = call.arguments(stage).copied().collect();
    let results: Vec<SSAValue> = call.results(stage).map(|r| (*r).into()).collect();
    let order = query::graph_order(stage, body).ok_or(InlineError::Cycle)?;
    let yields = query::yields(stage, body);
    let mut map = IRMap::default();
    for (port, argument) in query::ports(stage, body).into_iter().zip(arguments) {
        map.map_value(port, argument);
    }
    for node in order {
        let copy = rewriter.clone_statement(node, &mut map)?;
        rewriter.insert(InsertionPoint::DiGraph(graph), copy)?;
    }
    for (result, value) in results.into_iter().zip(yields) {
        rewriter.replace_all_uses(result, map.value(value).unwrap_or(value))?;
    }
    rewriter.erase_statement(call)?;
    Ok(())
}
