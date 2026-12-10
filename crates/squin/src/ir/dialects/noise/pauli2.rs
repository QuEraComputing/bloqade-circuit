//! Define the two-qubit Pauli channel.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;
use smallvec::smallvec;

use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::SquinType;

/// Apply one of the 15 two-qubit Pauli errors to two qubits, each with its own probability.
///
/// `probabilities` holds 15 values in the order `ix`, `iy`, `iz`, `xi`, `xx`,
/// `xy`, `xz`, `yi`, `yx`, `yy`, `yz`, `zi`, `zx`, `zy`, `zz`. The first
/// letter acts on `first`, and the second letter acts on `second`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$pauli_channel2({probabilities}) {first}, {second}")]
pub struct PauliChannel2 {
    pub probabilities: Vec<SSAValue>,
    pub first: SSAValue,
    pub second: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub first_out: ResultValue,
    #[kirin(type = SquinType::Qubit)]
    pub second_out: ResultValue,
}

impl Threads for PauliChannel2 {
    fn threads(&self) -> Pairs {
        smallvec![(self.first, self.first_out), (self.second, self.second_out)]
    }
}
