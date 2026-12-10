//! Define `SquinType`, the type of every squin value, and its lattice.

use kirin_arith::ArithType;
use std::fmt;

use kirin::prelude::{HasBottom, HasTop, Lattice, Placeholder, TypeLattice, TypeResolution};

use super::{ArrayType, Tuple, VectorType};

/// Name the type of each value of a squin program.
///
/// `Qubit` and an array of qubits are the linear types. A program must use
/// each value of a linear type exactly once.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SquinType {
    /// The type of a value that the compiler knows nothing about.
    Any,
    /// The type of a value that no execution produces.
    Bottom,
    /// A numeric type from Kirin's arithmetic dialect.
    Number(ArithType),
    /// A truth value, such as the condition of an `if`.
    Bool,
    /// A fixed number of elements, such as `Array[Qubit; 3]`.
    Array(ArrayType),
    /// A number of classical elements that only the run time knows, such as `Vector[Int]`.
    Vector(VectorType),
    /// One qubit at one point in the program.
    Qubit,
    /// The results of a kernel with more than one result, such as `(Qubit, Bool)`.
    ///
    /// Only a signature holds a tuple. No value has a tuple type.
    Tuple(Tuple),
}

impl SquinType {
    /// Check whether the type belongs to Kirin's arithmetic dialect.
    pub fn is_number(self) -> bool {
        matches!(self, SquinType::Number(_))
    }

    /// Check whether a program must use a value of this type exactly once.
    pub fn is_linear(self) -> bool {
        match self {
            Self::Array(array) => array.element.ty().is_linear(),
            Self::Qubit => true,
            _ => false,
        }
    }
}

impl Lattice for SquinType {
    fn is_subseteq(&self, other: &Self) -> bool {
        use SquinType::{Any, Bottom};
        match (*self, *other) {
            (Bottom, _) | (_, Any) => true,
            (SquinType::Tuple(left), SquinType::Tuple(right)) => left.is_subseteq(right),
            (left, right) => left == right,
        }
    }

    fn join(&self, other: &Self) -> Self {
        use SquinType::{Any, Bottom};
        match (*self, *other) {
            (Bottom, ty) | (ty, Bottom) => ty,
            (SquinType::Tuple(left), SquinType::Tuple(right)) => {
                left.join(right).map_or(Any, SquinType::Tuple)
            }
            (left, right) if left == right => left,
            _ => Any,
        }
    }

    fn meet(&self, other: &Self) -> Self {
        use SquinType::{Any, Bottom};
        match (*self, *other) {
            (Any, ty) | (ty, Any) => ty,
            (SquinType::Tuple(left), SquinType::Tuple(right)) => {
                left.meet(right).map_or(Bottom, SquinType::Tuple)
            }
            (left, right) if left == right => left,
            _ => Bottom,
        }
    }
}

impl HasBottom for SquinType {
    fn bottom() -> Self {
        SquinType::Bottom
    }
}

impl HasTop for SquinType {
    fn top() -> Self {
        SquinType::Any
    }
}

impl TypeLattice for SquinType {}

/// Treat `Any` and `Bottom` as open, so a builder checks an operand type only when both types are exact.
impl TypeResolution for SquinType {
    fn is_resolved(&self) -> bool {
        !matches!(self, SquinType::Any | SquinType::Bottom)
    }
}

impl Placeholder for SquinType {
    fn placeholder() -> Self {
        SquinType::Any
    }
}

impl fmt::Display for SquinType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SquinType::Any => write!(f, "Any"),
            SquinType::Bottom => write!(f, "Bottom"),
            SquinType::Number(ty) => write!(f, "{ty}"),
            SquinType::Bool => write!(f, "Bool"),
            SquinType::Array(array) => write!(f, "Array[{}; {}]", array.element, array.len),
            SquinType::Vector(vector) => write!(f, "Vector[{}]", vector.element),
            SquinType::Qubit => write!(f, "Qubit"),
            SquinType::Tuple(tuple) => write!(f, "{tuple}"),
        }
    }
}

impl From<ArithType> for SquinType {
    fn from(ty: ArithType) -> Self {
        Self::Number(ty)
    }
}
