//! Define `SquinType`, the type of every squin value, and its lattice.

use kirin_arith::ArithType;
use std::fmt;

use kirin::prelude::{HasBottom, HasTop, Lattice, Placeholder, TypeLattice};

use super::{Element, Length, TensorType, Tuple};

/// Name the type of each value of a squin program.
///
/// `Wire`, `Slot` and a tensor of wires are the linear types. A program must use each
/// value of a linear type exactly once.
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
    /// The result of one measurement.
    MeasurementResult,
    /// Store elements in row-major order. A wire tensor carries its outstanding borrow count.
    Tensor(TensorType<Element>),
    /// One qubit at one point in the program.
    Wire,
    /// A token for one empty element of a register.
    ///
    /// `borrow` makes the token, and `release` consumes it to fill the element.
    Slot,
    /// The results of a kernel with more than one result, such as `(Wire, MeasurementResult)`.
    ///
    /// Only a signature holds a tuple. No value has a tuple type.
    Tuple(Tuple),
}

impl SquinType {
    /// Return the type of a register of `len` qubits with every element in place.
    pub fn register(len: Length) -> Self {
        Self::tensor(Element::Wire, len)
    }

    /// Check whether the type belongs to Kirin's arithmetic dialect.
    pub fn is_number(self) -> bool {
        matches!(self, SquinType::Number(_))
    }

    /// Check whether a program must use a value of this type exactly once.
    pub fn is_linear(self) -> bool {
        match self {
            Self::Tensor(tensor) => tensor.element.ty().is_linear(),
            Self::Wire | Self::Slot => true,
            _ => false,
        }
    }
}

impl Lattice for SquinType {
    fn is_subseteq(&self, other: &Self) -> bool {
        use SquinType::{Any, Bottom, Tensor};
        match (*self, *other) {
            (Bottom, _) | (_, Any) => true,
            (Tensor(a), Tensor(b)) => {
                a.element == b.element && a.lent == b.lent && a.shape.is_subseteq(b.shape)
            }
            (SquinType::Tuple(left), SquinType::Tuple(right)) => left.is_subseteq(right),
            (left, right) => left == right,
        }
    }

    fn join(&self, other: &Self) -> Self {
        use SquinType::{Any, Bottom, Tensor};
        match (*self, *other) {
            (Bottom, ty) | (ty, Bottom) => ty,
            (Tensor(a), Tensor(b)) if a.element == b.element && a.lent == b.lent => a
                .shape
                .join(b.shape)
                .map_or(Any, |shape| Tensor(TensorType { shape, ..a })),
            (SquinType::Tuple(left), SquinType::Tuple(right)) => {
                left.join(right).map_or(Any, SquinType::Tuple)
            }
            (left, right) if left == right => left,
            _ => Any,
        }
    }

    fn meet(&self, other: &Self) -> Self {
        use SquinType::{Any, Bottom, Tensor};
        match (*self, *other) {
            (Any, ty) | (ty, Any) => ty,
            (Tensor(a), Tensor(b)) if a.element == b.element && a.lent == b.lent => a
                .shape
                .meet(b.shape)
                .map_or(Bottom, |shape| Tensor(TensorType { shape, ..a })),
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
            SquinType::MeasurementResult => write!(f, "MeasurementResult"),
            SquinType::Tensor(tensor) => {
                write!(f, "Tensor[{}; {}", tensor.element, tensor.shape)?;
                if tensor.lent != 0 {
                    write!(f, "; lent={}", tensor.lent)?;
                }
                write!(f, "]")
            }
            SquinType::Wire => write!(f, "Wire"),
            SquinType::Slot => write!(f, "Slot"),
            SquinType::Tuple(tuple) => write!(f, "{tuple}"),
        }
    }
}

impl From<ArithType> for SquinType {
    fn from(ty: ArithType) -> Self {
        Self::Number(ty)
    }
}
