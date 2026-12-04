//! Write the statements of the measurement dialect.
//!
//! ppvm encodes an outcome as a `u32`: 0 for zero, 1 for one and 2 for a lost atom.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::measurement::*;

/// Compare the outcome in the slot of `result` with `code` and store the answer.
fn outcome(
    emitter: &mut PpvmEmitter<'_>,
    result: SSAValue,
    answer: SSAValue,
    code: u32,
) -> Result<(), PpvmError> {
    emitter.load(result)?;
    emitter.line(format!("cpu::cpu.const u32, {code}"));
    emitter.line("cpu::cpu.eq u32".to_string());
    emitter.result(answer)
}

/// Write the rule of each outcome test with the code that it compares against.
macro_rules! outcome_tests {
    ($($statement:ident => $code:literal),+) => {$(
        impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for $statement {
            fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
                outcome(emitter, self.result, self.answer.into(), $code)
            }
        }
    )+};
}

outcome_tests!(IsZero => 0, IsOne => 1, IsLost => 2);
