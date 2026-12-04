//! Define the measurement dialect: the statements on measurement results.
//!
//! A measurement of a neutral atom ends in one of three ways: the qubit is
//! zero, the qubit is one, or the atom is lost. A `MeasurementResult` holds
//! that outcome, and `is_zero`, `is_one` and `is_lost` read it as a `Bool`.
//! A result is immutable, so every statement here is pure.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use crate::ir::macros::{delegate, plain};
use kirin::prelude::*;
use kirin_interpreter::Interpretable;

use crate::ir::traits::Threads;
use crate::ir::types::SquinType;

/// Tell whether `result` found the qubit in the zero state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$is_zero {result}")]
pub struct IsZero {
    pub result: SSAValue,
    #[kirin(type = SquinType::Bool)]
    pub answer: ResultValue,
}

/// Tell whether `result` found the qubit in the one state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$is_one {result}")]
pub struct IsOne {
    pub result: SSAValue,
    #[kirin(type = SquinType::Bool)]
    pub answer: ResultValue,
}

/// Tell whether the atom was lost before `result` could find a state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$is_lost {result}")]
pub struct IsLost {
    pub result: SSAValue,
    #[kirin(type = SquinType::Bool)]
    pub answer: ResultValue,
}

/// Hold one statement of the measurement dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(pure, builders, type = SquinType)]
pub enum MeasurementOp {
    IsZero(IsZero),
    IsOne(IsOne),
    IsLost(IsLost),
}

delegate!(MeasurementOp {
    IsZero,
    IsOne,
    IsLost
});

plain!(Threads, for IsZero, IsOne, IsLost);
