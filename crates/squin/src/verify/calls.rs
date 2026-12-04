//! Check each call of a stage against the signature of its callee, and reject recursion.
//!
//! A call names its callee by a symbol of the stage, such as `@prep`. The
//! signature of the callee lives in the program, so this check reads the
//! whole program. It runs apart from `verify`, which reads one stage.

use std::collections::HashMap;

use kirin::prelude::*;

use super::type_check::fits;
use super::violation::{Report, Violation};
use crate::ir::types::SquinType;
use crate::ir::{Language, Program, SquinStage, query};

/// Check every call of the stage `stage` and return each violation.
///
/// A call must name a kernel of the same stage, pass one argument of a
/// fitting type for each parameter, and give one result for each value that
/// the callee yields. No kernel may reach itself through its calls.
pub fn calls(program: &Program, stage: &str) -> Result<(), Vec<Violation>> {
    let Some(id) = program.stage_by_name(stage) else {
        return Err(vec![Violation::UnknownCallee {
            callee: format!("the stage @{stage}"),
        }]);
    };
    match program.stage(id) {
        Some(SquinStage::Kernel(info)) => check(program, info),
        None => Ok(()),
    }
}

fn check<L: Language>(program: &Program, stage: &StageInfo<L>) -> Result<(), Vec<Violation>> {
    let functions = query::named_functions(program, stage);
    let mut report = Report::default();
    let mut edges: HashMap<String, Vec<String>> = HashMap::new();
    for (caller, id) in &functions {
        let roots = query::live(id.expect_info(stage))
            .into_iter()
            .filter_map(|spec| query::kernel_graph(stage, *spec.definition()));
        for graph in roots.flat_map(|root| query::nested_graphs(stage, root)) {
            for node in graph.expect_info(stage).nodes() {
                let Some(call) = node.definition(stage).call() else {
                    continue;
                };
                let Some(callee) = query::callee(stage, call) else {
                    report.add(Violation::UnknownCallee {
                        callee: "a call that names no function".into(),
                    });
                    continue;
                };
                let signature = match query::resolve_kernel(stage, &functions, &callee) {
                    Ok(Some((signature, _))) => signature,
                    Ok(None) => {
                        report.add(Violation::UnknownCallee {
                            callee: format!("@{callee}"),
                        });
                        continue;
                    }
                    Err(error) => {
                        report.add(error.into());
                        continue;
                    }
                };
                arguments(stage, node, signature, &mut report);
                edges.entry(caller.clone()).or_default().push(callee);
            }
        }
    }
    for function in cycles(&edges) {
        report.add(Violation::Recursion {
            function: format!("@{function}"),
        });
    }
    report.finish()
}

/// Check the arguments and the results of the call `node` against `signature`.
fn arguments<L: Language>(
    stage: &StageInfo<L>,
    node: Statement,
    signature: &Signature<SquinType>,
    report: &mut Report,
) {
    let ty = |value: SSAValue| *value.expect_info(stage).ty();
    let named = |value: SSAValue| super::Named {
        value,
        name: query::name(stage, value),
    };
    let arguments: Vec<SSAValue> = node.arguments(stage).copied().collect();
    let results: Vec<SSAValue> = node.results(stage).map(|result| (*result).into()).collect();
    let returns = signature.ret().returns();
    for (values, types, into_value) in [
        (&arguments, signature.params().to_vec(), true),
        (&results, returns, false),
    ] {
        if values.len() != types.len() {
            report.add(Violation::Arity {
                expected: types.len(),
                found: values.len(),
            });
            continue;
        }
        for (value, declared) in values.iter().zip(types) {
            // An argument flows into a parameter, and a returned value flows into a result.
            let ok = match into_value {
                true => fits(ty(*value), declared),
                false => fits(declared, ty(*value)),
            };
            if !ok {
                let (found, expected) = (ty(*value), declared.to_string());
                report.add(Violation::Type {
                    value: named(*value),
                    found,
                    expected,
                });
            }
        }
    }
}

/// Return each function that reaches itself through `edges`, once.
fn cycles(edges: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for start in edges.keys() {
        let mut stack: Vec<&String> = edges
            .get(start)
            .map(|next| next.iter().collect())
            .unwrap_or_default();
        let mut seen: Vec<&String> = Vec::new();
        while let Some(function) = stack.pop() {
            if function == start {
                found.push(start.clone());
                break;
            }
            if seen.contains(&function) {
                continue;
            }
            seen.push(function);
            stack.extend(edges.get(function).into_iter().flatten());
        }
    }
    found.sort();
    found
}
