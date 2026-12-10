//! Define the gate dialect: one struct for each family of unitary gates.
//!
//! A family is a set of gates with the same operands, such as `x`, `y` and
//! `z`. The first field of a struct names the gate of its family, and the
//! format starts with that name, so `%b = x %a` parses as a `Pauli` with the
//! name `x`. Angles are in turns, so an angle of 0.5 is a rotation by pi.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

mod multi;
mod names;

use kirin::prelude::*;
use kirin_interpreter::Interpretable;
use smallvec::smallvec;

use crate::ir::macros::delegate;
use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::SquinType;

pub use multi::{Ccz, Controlled, Swap};
pub use names::{ControlledName, PauliName, RootName, RotationName};

/// Apply the Pauli gate `name` to one qubit.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "{name} {qubit}")]
pub struct Pauli {
    pub name: PauliName,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Apply the Hadamard gate to one qubit.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$h {qubit}")]
pub struct H {
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Apply the root of a Pauli gate `name`, such as `s` or `t_dag`, to one qubit.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "{name} {qubit}")]
pub struct Root {
    pub name: RootName,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Rotate one qubit by `angle` about the axis of `name`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "{name}({angle}) {qubit}")]
pub struct Rotation {
    pub name: RotationName,
    pub angle: SSAValue,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Apply the general rotation of one qubit with three angles.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$u3({theta}, {phi}, {lam}) {qubit}")]
pub struct U3 {
    pub theta: SSAValue,
    pub phi: SSAValue,
    pub lam: SSAValue,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Apply an X rotation about an axis in the XY plane, then a Z rotation.
///
/// The gate equals `rz(-a)`, then `rx(x)`, then `rz(a + z)`, with `x` the
/// `x_exponent`, `z` the `z_exponent` and `a` the `axis_phase_exponent`.
/// All three angles are in turns, as in the Python squin statement `PhasedXZ`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$phased_xz({x_exponent}, {z_exponent}, {axis_phase_exponent}) {qubit}")]
pub struct PhasedXZ {
    pub x_exponent: SSAValue,
    pub z_exponent: SSAValue,
    pub axis_phase_exponent: SSAValue,
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Qubit)]
    pub qubit_out: ResultValue,
}

/// Pair the operand of each one-qubit gate with its result.
macro_rules! one_qubit {
    ($($gate:ty),+) => {$(
        impl Threads for $gate {
            fn threads(&self) -> Pairs {
                smallvec![(self.qubit, self.qubit_out)]
            }
        }
    )+};
}

one_qubit!(Pauli, H, Root, Rotation, U3, PhasedXZ);

/// Hold one statement of the gate dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(pure, builders, type = SquinType)]
pub enum Gate {
    Pauli(Pauli),
    H(H),
    Root(Root),
    Rotation(Rotation),
    Controlled(Controlled),
    Swap(Swap),
    Ccz(Ccz),
    U3(U3),
    PhasedXZ(PhasedXZ),
}

delegate!(Gate {
    Pauli,
    H,
    Root,
    Rotation,
    Controlled,
    Swap,
    Ccz,
    U3,
    PhasedXZ,
});

/// Call the macro `$callback` with every gate and the names of its angle fields.
///
/// The verifier and the analyses use this list to write the rule of each gate.
/// A gate with no entry here has no rule, and the crate does not compile.
macro_rules! for_each_gate {
    ($callback:ident) => {
        $callback! {
            Pauli; H; Root;
            Rotation(angle);
            Controlled; Swap; Ccz;
            U3(theta, phi, lam);
            PhasedXZ(x_exponent, z_exponent, axis_phase_exponent);
        }
    };
}

pub(crate) use for_each_gate;
