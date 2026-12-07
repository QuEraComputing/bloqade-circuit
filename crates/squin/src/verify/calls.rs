//! Check each call of a stage against the signature of its callee, and reject recursion.
//!
//! A call names its callee by a symbol of the stage, such as `@prep`. The
//! signature of the callee lives in the program, so this check reads the
//! whole program. It runs apart from `verify`, which reads one stage.

use kirin::prelude::*;

use super::type_check::fits;
use super::violation::{Report, Violation};
use crate::ir::calls::{self, CallFault, Callee};
use crate::ir::{Program, Squin, SquinStage, query};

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

/// Check every call of the kernel stage `stage` and return each violation.
fn check(program: &Program, stage: &StageInfo<Squin>) -> Result<(), Vec<Violation>> {
    let functions = query::named_functions(program, stage);
    let sites = calls::call_sites(stage, &functions);
    let mut report = Report::default();
    for site in &sites {
        match &site.callee {
            Ok(callee) => arguments(stage, site.node, callee, &mut report),
            Err(fault) => report.add(fault_violation(fault)),
        }
    }
    for function in calls::recursive(&sites) {
        report.add(Violation::Recursion {
            function: format!("@{function}"),
        });
    }
    report.finish()
}

/// Turn the reason that a call selects no kernel into a violation.
fn fault_violation(fault: &CallFault) -> Violation {
    match fault {
        CallFault::Unnamed => Violation::UnknownCallee {
            callee: "a call that names no function".into(),
        },
        CallFault::Unknown(name) => Violation::UnknownCallee {
            callee: format!("@{name}"),
        },
        CallFault::Ambiguous(error) => error.clone().into(),
    }
}

/// Check the arguments and the results of the call `node` against the signature of `callee`.
fn arguments(stage: &StageInfo<Squin>, node: Statement, callee: &Callee<'_>, report: &mut Report) {
    let signature = callee.signature;
    let view = super::program::Program::new(stage);
    let ty = |value: SSAValue| view.ty(value);
    let arguments: Vec<SSAValue> = node.arguments(stage).copied().collect();
    let results: Vec<SSAValue> = node.results(stage).map(|result| (*result).into()).collect();
    let returns = signature.ret().returns();
    let sides = [
        (&arguments, signature.params().to_vec(), true),
        (&results, returns, false),
    ];
    for ((values, types, into_value), count) in sides.into_iter().zip(callee.counts(stage, node)) {
        if count.expected != count.found {
            report.add(Violation::Arity {
                statement: view.site(node),
                expected: count.expected,
                found: count.found,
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
                    value: view.named(*value),
                    found,
                    expected,
                });
            }
        }
    }
}
