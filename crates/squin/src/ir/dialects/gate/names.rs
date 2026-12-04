//! Name the variants of each gate struct, such as `s` and `s_dag` of `Root`.
//!
//! Each name parses and prints as the keyword of its gate. A struct of the
//! gate dialect holds one of these names as its first field, so one struct
//! covers a family of gates.

use kirin::prelude::*;

/// Name one Pauli gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PauliName {
    #[chumsky(format = "x")]
    X,
    #[chumsky(format = "y")]
    Y,
    #[chumsky(format = "z")]
    Z,
}

/// Name one square root or fourth root of a Pauli gate, or its inverse.
///
/// `s` is the square root of `z`, `t` is the fourth root of `z`, and
/// `sqrt_x` and `sqrt_y` are the square roots of `x` and `y`. A name that
/// ends in `_dag` is the inverse of the name without it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RootName {
    #[chumsky(format = "s")]
    S,
    #[chumsky(format = "s_dag")]
    SDag,
    #[chumsky(format = "t")]
    T,
    #[chumsky(format = "t_dag")]
    TDag,
    #[chumsky(format = "sqrt_x")]
    SqrtX,
    #[chumsky(format = "sqrt_x_dag")]
    SqrtXDag,
    #[chumsky(format = "sqrt_y")]
    SqrtY,
    #[chumsky(format = "sqrt_y_dag")]
    SqrtYDag,
}

impl RootName {
    /// Return the gate whose product with this gate is the identity, such as `s_dag` for `s`.
    pub fn inverse(self) -> Self {
        use RootName::*;
        match self {
            S => SDag,
            SDag => S,
            T => TDag,
            TDag => T,
            SqrtX => SqrtXDag,
            SqrtXDag => SqrtX,
            SqrtY => SqrtYDag,
            SqrtYDag => SqrtY,
        }
    }
}

/// Name one rotation of one qubit about an axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RotationName {
    #[chumsky(format = "rx")]
    Rx,
    #[chumsky(format = "ry")]
    Ry,
    #[chumsky(format = "rz")]
    Rz,
}

/// Name one gate that applies a Pauli to a target qubit if a control qubit is in the one state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ControlledName {
    #[chumsky(format = "cx")]
    CX,
    #[chumsky(format = "cy")]
    CY,
    #[chumsky(format = "cz")]
    CZ,
}
