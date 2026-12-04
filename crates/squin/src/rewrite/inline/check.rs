//! Check every call of a stage before the inline pass edits anything.

use std::collections::HashMap;

use kirin::prelude::*;

use super::InlineError;
use crate::ir::{Language, query};

/// Check that each call of `stage` names one kernel and fits its arity, and that no kernel reaches itself.
pub(super) fn calls<L: Language>(
    stage: &StageInfo<L>,
    functions: &query::NamedFunctions,
) -> Result<(), InlineError> {
    let mut edges: HashMap<&String, Vec<String>> = HashMap::new();
    for (caller, id) in functions {
        let roots = query::live(id.expect_info(stage))
            .into_iter()
            .filter_map(|spec| query::kernel_graph(stage, *spec.definition()));
        for graph in roots.flat_map(|root| query::nested_graphs(stage, root)) {
            for node in graph.expect_info(stage).nodes() {
                let Some(call) = node.definition(stage).call() else {
                    continue;
                };
                let unnamed = || InlineError::UnknownCallee("a call that names no function".into());
                let callee = query::callee(stage, call).ok_or_else(unnamed)?;
                let Some((_, body)) = query::resolve_kernel(stage, functions, &callee)? else {
                    return Err(InlineError::UnknownCallee(format!("@{callee}")));
                };
                let ports = query::ports(stage, body).len();
                let yields = query::yields(stage, body).len();
                let arguments = node.arguments(stage).count();
                let results = node.results(stage).count();
                for (expected, found) in [(ports, arguments), (yields, results)] {
                    if expected != found {
                        let callee = format!("@{callee}");
                        return Err(InlineError::Arity {
                            callee,
                            expected,
                            found,
                        });
                    }
                }
                edges.entry(caller).or_default().push(callee);
            }
        }
    }
    match edges.keys().find(|start| reaches(&edges, start)) {
        Some(function) => Err(InlineError::Recursion(format!("@{function}"))),
        None => Ok(()),
    }
}

/// Tell whether `start` reaches itself through the calls in `edges`.
fn reaches(edges: &HashMap<&String, Vec<String>>, start: &String) -> bool {
    let mut stack: Vec<&String> = edges.get(start).into_iter().flatten().collect();
    let mut seen: Vec<&String> = Vec::new();
    while let Some(function) = stack.pop() {
        if function == start {
            return true;
        }
        if !seen.contains(&function) {
            seen.push(function);
            stack.extend(edges.get(function).into_iter().flatten());
        }
    }
    false
}
