//! Define the channels that lose an atom or leak a qubit out of its two levels.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;
use smallvec::smallvec;

use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::SquinType;

/// Lose the atom of the qubit that `qubit` names with probability `p`.
///
/// A later measurement of a lost atom gives `false`. Only the ppvm record shows the loss.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$qubit_loss({p}) {qubit}")]
pub struct QubitLoss {
    pub p: SSAValue,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Leak the qubit that `qubit` names into the zero state with probability `p0` and into the one state with probability `p1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$qubit_leakage({p0}, {p1}) {qubit}")]
pub struct QubitLeakage {
    pub p0: SSAValue,
    pub p1: SSAValue,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Lose the atoms of all qubits that `qubits` names together with probability `p`.
///
/// The text names one type for each output qubit, as in
/// `%a1, %b1 = correlated_loss(%p) %a, %b -> Qubit, Qubit`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$correlated_loss({p}) {qubits} -> {qubits_out:type}")]
pub struct CorrelatedLoss {
    pub p: SSAValue,
    pub qubits: Vec<SSAValue>,
    pub qubits_out: Vec<ResultValue>,
}

impl Threads for QubitLoss {
    fn threads(&self) -> Pairs {
        smallvec![(self.qubit, self.qubit_out)]
    }
}

impl Threads for QubitLeakage {
    fn threads(&self) -> Pairs {
        smallvec![(self.qubit, self.qubit_out)]
    }
}

impl Threads for CorrelatedLoss {
    fn threads(&self) -> Pairs {
        self.qubits
            .iter()
            .copied()
            .zip(self.qubits_out.iter().copied())
            .collect()
    }
}
