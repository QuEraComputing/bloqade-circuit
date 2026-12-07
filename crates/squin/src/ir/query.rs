//! Answer questions about the kernels and the graphs of a stage.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use kirin_function::{Call, CallLike};

use kirin::prelude::*;
use petgraph::Direction;
use petgraph::stable_graph::NodeIndex;
use petgraph::visit::EdgeRef;

use super::types::SquinType;
use super::{Program, Squin};

/// Return the definition statement of every live function specialization of `stage`.
pub fn functions<L: Dialect>(stage: &StageInfo<L>) -> Vec<Statement> {
    let functions = stage.staged_function_arena().iter();
    functions
        .flat_map(|function| live(function))
        .map(|specialization| *specialization.definition())
        .collect()
}

/// Return the specializations of `staged` that no redefinition has invalidated.
///
/// `rewrite::inline` redefines a kernel, and Kirin keeps the old
/// specialization in the arena with an invalidated flag.
pub fn live<L: Dialect>(staged: &StagedFunctionInfo<L>) -> Vec<&SpecializedFunctionInfo<L>> {
    let specializations = staged.specializations().iter();
    specializations
        .filter(|specialization| !specialization.is_invalidated())
        .collect()
}

/// Return the body graph of the kernel `function`, or `None` if `function` is no kernel.
pub fn kernel_graph(stage: &StageInfo<Squin>, function: Statement) -> Option<DiGraph> {
    function
        .definition(stage)
        .kernel()
        .map(|kernel| kernel.body)
}

/// Return `root` and every graph below it, each graph before the graphs that its nodes own.
pub fn nested_graphs<L: Dialect>(stage: &StageInfo<L>, root: DiGraph) -> Vec<DiGraph> {
    let owned = |statement: Statement| statement.definition(stage).digraphs().copied();
    let mut found = vec![root];
    let mut next = 0;
    while let Some(graph) = found.get(next).copied() {
        found.extend(graph.expect_info(stage).nodes().flat_map(owned));
        next += 1;
    }
    found
}

/// Return every dataflow graph of every kernel of `stage`.
pub fn all_graphs(stage: &StageInfo<Squin>) -> Vec<DiGraph> {
    let roots = functions(stage).into_iter();
    let roots = roots.filter_map(|function| kernel_graph(stage, function));
    roots.flat_map(|root| nested_graphs(stage, root)).collect()
}

/// Return the ports of `graph`, the edge ports first and the capture ports after them.
pub fn ports<L: Dialect>(stage: &StageInfo<L>, graph: DiGraph) -> Vec<SSAValue> {
    let ports = graph.expect_info(stage).ports();
    ports.iter().map(|port| (*port).into()).collect()
}

/// Return the values that `graph` yields, in order.
pub fn yields<L: Dialect>(stage: &StageInfo<L>, graph: DiGraph) -> Vec<SSAValue> {
    graph.expect_info(stage).yields().to_vec()
}

/// Return the name of `graph`, such as `inject` for `^inject`, if it has one.
pub fn graph_name<L: Dialect>(stage: &StageInfo<L>, graph: DiGraph) -> Option<String> {
    let symbol = graph.expect_info(stage).name()?;
    Some(stage.symbol_table().resolve(symbol)?.to_string())
}

/// Return the nodes of `graph` with each node after the nodes whose results it reads.
///
/// Kirin keeps the nodes in statement order, and a rewrite can add a node
/// after the nodes that read it. Among the nodes that are ready, the order
/// keeps the statement order, so the result follows the program text where
/// it can. The result is `None` if the graph has a cycle, which Kirin accepts
/// as IR and the verifier rejects.
pub fn graph_order<L: Dialect>(stage: &StageInfo<L>, graph: DiGraph) -> Option<Vec<Statement>> {
    let info = graph.expect_info(stage);
    let topology = info.graph();
    let rank: HashMap<Statement, usize> = info.nodes().enumerate().map(|(i, s)| (s, i)).collect();
    let mut waiting: HashMap<NodeIndex, usize> = topology
        .node_indices()
        .map(|node| {
            (
                node,
                topology.edges_directed(node, Direction::Incoming).count(),
            )
        })
        .collect();
    let mut ready: BinaryHeap<Reverse<(usize, NodeIndex)>> = waiting
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(node, _)| Reverse((rank[&topology[*node]], *node)))
        .collect();
    let mut order = Vec::with_capacity(rank.len());
    while let Some(Reverse((_, node))) = ready.pop() {
        order.push(topology[node]);
        for edge in topology.edges_directed(node, Direction::Outgoing) {
            let count = waiting.get_mut(&edge.target())?;
            *count -= 1;
            if *count == 0 {
                ready.push(Reverse((rank[&topology[edge.target()]], edge.target())));
            }
        }
    }
    (order.len() == rank.len()).then_some(order)
}

/// Return the name of `value` in the program text, such as `%a1`.
pub fn name<L: Dialect>(stage: &StageInfo<L>, value: SSAValue) -> String {
    let symbol = value.expect_info(stage).name();
    match symbol.and_then(|symbol| stage.symbol_table().resolve(symbol)) {
        Some(name) => format!("%{name}"),
        None => value.to_string(),
    }
}

/// Map each function name of a stage to its staged function.
pub(crate) type NamedFunctions = HashMap<String, StagedFunction>;

/// Return each live staged function of `stage` by its name.
pub(crate) fn named_functions(program: &Program, stage: &StageInfo<Squin>) -> NamedFunctions {
    stage
        .staged_function_arena()
        .iter()
        .filter(|staged| !staged.is_invalidated())
        .filter_map(|staged| Some((program.resolve(staged.name()?)?.to_string(), staged.id())))
        .collect()
}

/// Tell that a named call selects a function with more than one live specialization.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("The named call to @{name} requires one live specialization. The function has {count}.")]
pub struct AmbiguousCallee {
    /// Hold the name of the function.
    pub name: String,
    /// Count the live specializations of the function.
    pub count: usize,
}

/// Resolve a named call with the same specialization rule as the Kirin interpreter.
pub(crate) fn resolve_kernel<'a>(
    stage: &'a StageInfo<Squin>,
    functions: &NamedFunctions,
    name: &str,
) -> Result<Option<(&'a Signature<SquinType>, DiGraph)>, AmbiguousCallee> {
    let Some(id) = functions.get(name) else {
        return Ok(None);
    };
    let staged = id.expect_info(stage);
    let specialization = match staged.unique_live_specialization() {
        Ok(id) => id.expect_info(stage),
        Err(UniqueLiveSpecializationError::NoSpecialization) => return Ok(None),
        Err(UniqueLiveSpecializationError::Ambiguous { count }) => {
            return Err(AmbiguousCallee {
                name: name.to_string(),
                count,
            });
        }
    };
    Ok(kernel_graph(stage, *specialization.definition())
        .map(|body| (specialization.signature(), body)))
}

/// Return the signature and graph of each kernel that a named call can select.
pub fn kernels(
    program: &Program,
    stage: &StageInfo<Squin>,
) -> HashMap<String, (Signature<SquinType>, DiGraph)> {
    let functions = named_functions(program, stage);
    functions
        .keys()
        .filter_map(|name| {
            let (signature, body) = resolve_kernel(stage, &functions, name).ok()??;
            Some((name.clone(), (signature.clone(), body)))
        })
        .collect()
}

/// Return the name of the kernel that `call` runs, such as `prep` for `@prep`.
pub fn callee<L: Dialect>(stage: &StageInfo<L>, call: &Call<SquinType>) -> Option<String> {
    match call {
        Call::Named(named) => stage.symbol_table().resolve(named.target()).cloned(),
        _ => None,
    }
}
