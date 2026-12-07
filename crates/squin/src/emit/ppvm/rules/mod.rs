//! Give each squin statement and each Kirin statement in squin its `EmitPpvm` rule.
//!
//! Each file holds the rules of one dialect. A rule reads the slots of its
//! operands from the engine, writes its instructions, and gives its results
//! slots. The derived `Interpretable` of `Squin` and of the squin wrapper
//! enums dispatches each statement to its rule.

mod classical;
mod control;
mod gate;
mod measurement;
mod noise;
mod qubit;
mod register;
mod tensor;
mod update;

use super::PpvmError;

/// Return the error for a construct `what` that the ppvm emitter cannot lower.
fn unsupported(what: &str) -> PpvmError {
    PpvmError::Unsupported(what.to_string())
}
