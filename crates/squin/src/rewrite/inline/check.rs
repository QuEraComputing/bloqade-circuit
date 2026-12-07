//! Check every call of a stage before the inline pass edits anything.

use kirin::prelude::*;

use super::InlineError;
use crate::ir::calls::{self, CallFault, Count};
use crate::ir::{Language, query};

/// Check that each call of `stage` names one kernel and fits its arity, and that no kernel reaches itself.
pub(super) fn calls<L: Language>(
    stage: &StageInfo<L>,
    functions: &query::NamedFunctions,
) -> Result<(), InlineError> {
    let sites = calls::call_sites(stage, functions);
    for site in &sites {
        let callee = site.callee.as_ref().map_err(InlineError::from_fault)?;
        for Count { expected, found } in callee.counts(stage, site.node) {
            if expected != found {
                let callee = format!("@{}", callee.name);
                return Err(InlineError::Arity {
                    callee,
                    expected,
                    found,
                });
            }
        }
    }
    match calls::recursive(&sites).into_iter().next() {
        Some(function) => Err(InlineError::Recursion(format!("@{function}"))),
        None => Ok(()),
    }
}

impl InlineError {
    /// Turn the reason that a call selects no kernel into an inline error.
    pub(super) fn from_fault(fault: &CallFault) -> Self {
        match fault {
            CallFault::Unnamed => Self::UnknownCallee("a call that names no function".into()),
            CallFault::Unknown(name) => Self::UnknownCallee(format!("@{name}")),
            CallFault::Ambiguous(error) => Self::AmbiguousCallee(error.clone()),
        }
    }
}
