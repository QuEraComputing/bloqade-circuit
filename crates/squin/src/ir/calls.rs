//! Walk the named calls of a stage, resolve each callee, and find recursion.
//!
//! The verifier and the inline pass both check calls with this walk. Each of
//! them turns a `CallFault` into its own error type.

use std::collections::BTreeMap;

use kirin::prelude::*;

use super::Language;
use super::query::{self, AmbiguousCallee, NamedFunctions};
use super::types::SquinType;

/// Hold one call of a live kernel, with the kernel that calls it and the kernel that it runs.
pub(crate) struct CallSite<'a> {
    pub(crate) caller: String,
    pub(crate) node: Statement,
    pub(crate) callee: Result<Callee<'a>, CallFault>,
}

/// Hold the kernel that a named call selects.
pub(crate) struct Callee<'a> {
    pub(crate) name: String,
    pub(crate) signature: &'a Signature<SquinType>,
    pub(crate) body: DiGraph,
}

/// Tell why a call selects no kernel.
pub(crate) enum CallFault {
    /// The call names no function.
    Unnamed,
    /// The call names a function that is no kernel of the stage.
    Unknown(String),
    /// The named function has more than one live specialization.
    Ambiguous(AmbiguousCallee),
}

/// Compare the number of values on one side of a call with the number that the callee graph has.
pub(crate) struct Count {
    pub(crate) expected: usize,
    pub(crate) found: usize,
}

/// Return every call in the live kernels of `stage`, sorted by the name of the calling kernel.
pub(crate) fn call_sites<'a, L: Language>(
    stage: &'a StageInfo<L>,
    functions: &NamedFunctions,
) -> Vec<CallSite<'a>> {
    let callers: BTreeMap<&String, &StagedFunction> = functions.iter().collect();
    let mut sites = Vec::new();
    for (caller, id) in callers {
        let roots = query::live(id.expect_info(stage))
            .into_iter()
            .filter_map(|spec| query::kernel_graph(stage, *spec.definition()));
        for graph in roots.flat_map(|root| query::nested_graphs(stage, root)) {
            for node in graph.expect_info(stage).nodes() {
                if node.definition(stage).call().is_some() {
                    let callee = resolve(stage, functions, node);
                    let caller = caller.clone();
                    sites.push(CallSite {
                        caller,
                        node,
                        callee,
                    });
                }
            }
        }
    }
    sites
}

/// Return the kernel that the call `node` runs.
pub(crate) fn resolve<'a, L: Language>(
    stage: &'a StageInfo<L>,
    functions: &NamedFunctions,
    node: Statement,
) -> Result<Callee<'a>, CallFault> {
    let call = node.definition(stage).call().ok_or(CallFault::Unnamed)?;
    let name = query::callee(stage, call).ok_or(CallFault::Unnamed)?;
    match query::resolve_kernel(stage, functions, &name) {
        Ok(Some((signature, body))) => Ok(Callee {
            name,
            signature,
            body,
        }),
        Ok(None) => Err(CallFault::Unknown(name)),
        Err(error) => Err(CallFault::Ambiguous(error)),
    }
}

impl Callee<'_> {
    /// Count the arguments of `node` against the callee ports, and its results against the callee yields.
    pub(crate) fn counts<L: Language>(&self, stage: &StageInfo<L>, node: Statement) -> [Count; 2] {
        let ports = query::ports(stage, self.body).len();
        let yields = query::yields(stage, self.body).len();
        [
            Count {
                expected: ports,
                found: node.arguments(stage).count(),
            },
            Count {
                expected: yields,
                found: node.results(stage).count(),
            },
        ]
    }
}

/// Return each kernel that reaches itself through the calls of `sites`, once and sorted by name.
pub(crate) fn recursive(sites: &[CallSite<'_>]) -> Vec<String> {
    let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for site in sites {
        if let Ok(callee) = &site.callee {
            let next = edges.entry(site.caller.as_str()).or_default();
            next.push(callee.name.as_str());
        }
    }
    let reaches = |start: &str| {
        let mut stack: Vec<&str> = edges.get(start).into_iter().flatten().copied().collect();
        let mut seen: Vec<&str> = Vec::new();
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
    };
    let starts = edges.keys().copied();
    starts
        .filter(|start| reaches(start))
        .map(String::from)
        .collect()
}
