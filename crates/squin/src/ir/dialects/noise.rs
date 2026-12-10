//! Define the noise dialect: random errors that act on qubits like gates.
//!
//! A channel consumes one `Qubit` value for each qubit and returns one for each
//! qubit, as a gate does. Each probability is an `f64` from 0 to 1. A run of
//! the program draws the error at random. The struct attributes leave out
//! `pure`, so the rewrite driver keeps each channel in place.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

mod loss;
mod pauli2;

use kirin::prelude::*;
use kirin_interpreter::Interpretable;
use smallvec::smallvec;

use crate::ir::macros::delegate;
use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::SquinType;

pub use loss::{CorrelatedLoss, QubitLeakage, QubitLoss};
pub use pauli2::PauliChannel2;

/// Apply `x`, `y` or `z`, each with probability `p / 3`, to the qubit that `qubit` names.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$depolarize({p}) {qubit}")]
pub struct Depolarize {
    pub p: SSAValue,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Apply each of the 15 two-qubit Pauli errors, each with probability `p / 15`, to two qubits.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$depolarize2({p}) {first}, {second}")]
pub struct Depolarize2 {
    pub p: SSAValue,
    pub first: SSAValue,
    pub second: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub first_out: ResultValue,
    #[kirin(type = SquinType::Qubit)]
    pub second_out: ResultValue,
}

/// Apply `x` with probability `px`, `y` with probability `py` and `z` with probability `pz`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$pauli_channel({px}, {py}, {pz}) {qubit}")]
pub struct PauliChannel {
    pub px: SSAValue,
    pub py: SSAValue,
    pub pz: SSAValue,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Hold one statement of the noise dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(builders, type = SquinType)]
pub enum NoiseOp {
    Depolarize(Depolarize),
    Depolarize2(Depolarize2),
    PauliChannel(PauliChannel),
    PauliChannel2(PauliChannel2),
    QubitLoss(QubitLoss),
    QubitLeakage(QubitLeakage),
    CorrelatedLoss(CorrelatedLoss),
}

delegate!(NoiseOp {
    Depolarize,
    Depolarize2,
    PauliChannel,
    PauliChannel2,
    QubitLoss,
    QubitLeakage,
    CorrelatedLoss
});

impl Threads for Depolarize {
    fn threads(&self) -> Pairs {
        smallvec![(self.qubit, self.qubit_out)]
    }
}

impl Threads for Depolarize2 {
    fn threads(&self) -> Pairs {
        smallvec![(self.first, self.first_out), (self.second, self.second_out)]
    }
}

impl Threads for PauliChannel {
    fn threads(&self) -> Pairs {
        smallvec![(self.qubit, self.qubit_out)]
    }
}

/// Call the macro `$callback` with every channel of fixed shape and the names of its probability fields.
///
/// The verifier and the analyses use this list to write the rule of each
/// channel. `PauliChannel2` and `CorrelatedLoss` hold lists, so their rules
/// sit next to the rules of this list.
macro_rules! for_each_channel {
    ($callback:ident) => {
        $callback! {
            Depolarize(p);
            Depolarize2(p);
            PauliChannel(px, py, pz);
            QubitLoss(p);
            QubitLeakage(p0, p1);
        }
    };
}

pub(crate) use for_each_channel;
