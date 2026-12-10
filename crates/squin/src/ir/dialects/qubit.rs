//! Define the qubit dialect: the statements on single qubits.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;
use kirin_interpreter::Interpretable;
use smallvec::smallvec;

use crate::ir::macros::{delegate, no_threads};
use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::{Basis, SquinType};

/// Allocate one qubit in the zero state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$alloc")]
pub struct Alloc {
    #[kirin(type = SquinType::Qubit)]
    pub qubit: ResultValue,
}

/// End the life of the qubit that `qubit` names.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$free {qubit}")]
pub struct Free {
    pub qubit: SSAValue,
}

/// Measure the qubit that `qubit` names in `basis`, and end the life of the qubit.
///
/// The measurement consumes the qubit, as `free` does. Two measurements of
/// different qubits have no fixed order, so code reads each outcome by its
/// result value.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$measure {basis} {qubit}")]
pub struct Measure {
    pub basis: Basis,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Bool)]
    pub result: ResultValue,
}

/// Reset the qubit that `qubit` names to the zero state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$reset {qubit}")]
pub struct Reset {
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Hold one statement of the qubit dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(builders, type = SquinType)]
pub enum QubitOp {
    Alloc(Alloc),
    Free(Free),
    Measure(Measure),
    Reset(Reset),
}

delegate!(QubitOp {
    Alloc,
    Free,
    Measure,
    Reset
});

no_threads!(Alloc, Free, Measure);

impl Threads for Reset {
    fn threads(&self) -> Pairs {
        smallvec![(self.qubit, self.qubit_out)]
    }
}
