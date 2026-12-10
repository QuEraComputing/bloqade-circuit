//! Define the gates that act on two or three qubits.
//!
//! Each gate consumes one `Qubit` value for each qubit and returns one for
//! each qubit, in the same order. A result stays on the qubit of its
//! operand, so `swap` exchanges the states of two qubits and keeps each qubit in place.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;
use smallvec::smallvec;

use super::ControlledName;
use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::SquinType;

/// Apply the Pauli gate of `name` to `target` if `control` is in the one state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "{name} {control}, {target}")]
pub struct Controlled {
    pub name: ControlledName,
    pub control: SSAValue,
    pub target: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub control_out: ResultValue,
    #[kirin(type = SquinType::Qubit)]
    pub target_out: ResultValue,
}

/// Exchange the states of the qubits of `first` and `second`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$swap {first}, {second}")]
pub struct Swap {
    pub first: SSAValue,
    pub second: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub first_out: ResultValue,
    #[kirin(type = SquinType::Qubit)]
    pub second_out: ResultValue,
}

/// Apply a Z gate to `target` if both controls are in the one state.
///
/// The gate is symmetric in its three qubits, so the names only follow the
/// Python squin statement `CCZ(controls1, controls2, targets)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$ccz {first_control}, {second_control}, {target}")]
pub struct Ccz {
    pub first_control: SSAValue,
    pub second_control: SSAValue,
    pub target: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub first_control_out: ResultValue,
    #[kirin(type = SquinType::Qubit)]
    pub second_control_out: ResultValue,
    #[kirin(type = SquinType::Qubit)]
    pub target_out: ResultValue,
}

impl Threads for Controlled {
    fn threads(&self) -> Pairs {
        smallvec![
            (self.control, self.control_out),
            (self.target, self.target_out)
        ]
    }
}

impl Threads for Swap {
    fn threads(&self) -> Pairs {
        smallvec![(self.first, self.first_out), (self.second, self.second_out)]
    }
}

impl Threads for Ccz {
    fn threads(&self) -> Pairs {
        smallvec![
            (self.first_control, self.first_control_out),
            (self.second_control, self.second_control_out),
            (self.target, self.target_out)
        ]
    }
}
