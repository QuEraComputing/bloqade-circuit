//! Define the channels that lose an atom or leak a qubit out of its two levels.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;
use smallvec::smallvec;

use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::SquinType;

/// Lose the atom of the qubit of `wire` with probability `p`.
///
/// A later measurement of a lost atom gives a result for which `is_lost` holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$qubit_loss({p}) {wire}")]
pub struct QubitLoss {
    pub p: SSAValue,
    pub wire: SSAValue,
    #[kirin(type = SquinType::Wire)]
    pub wire_out: ResultValue,
}

/// Leak the qubit of `wire` into the zero state with probability `p0` and into the one state with probability `p1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$qubit_leakage({p0}, {p1}) {wire}")]
pub struct QubitLeakage {
    pub p0: SSAValue,
    pub p1: SSAValue,
    pub wire: SSAValue,
    #[kirin(type = SquinType::Wire)]
    pub wire_out: ResultValue,
}

/// Lose the atoms of all qubits of `wires` together with probability `p`.
///
/// The text names one type for each output wire, as in
/// `%a1, %b1 = correlated_loss(%p) %a, %b -> Wire, Wire`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$correlated_loss({p}) {wires} -> {wires_out:type}")]
pub struct CorrelatedLoss {
    pub p: SSAValue,
    pub wires: Vec<SSAValue>,
    pub wires_out: Vec<ResultValue>,
}

impl Threads for QubitLoss {
    fn threads(&self) -> Pairs {
        smallvec![(self.wire, self.wire_out)]
    }
}

impl Threads for QubitLeakage {
    fn threads(&self) -> Pairs {
        smallvec![(self.wire, self.wire_out)]
    }
}

impl Threads for CorrelatedLoss {
    fn threads(&self) -> Pairs {
        self.wires
            .iter()
            .copied()
            .zip(self.wires_out.iter().copied())
            .collect()
    }
}
