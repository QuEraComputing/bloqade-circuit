//! Define the element types of arrays and vectors.
//!
//! The split follows qec. An array element is a scalar quantum type, such as
//! one qubit, or a primitive classical type. A vector holds primitives only.

use std::fmt;

use kirin_arith::ArithType;

use super::SquinType;

/// Name the single qubit, the one scalar quantum type of squin.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QubitType;

/// Name a classical type that an array or a vector can hold.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PrimitiveType {
    /// A number of Kirin's arithmetic dialect, such as an `Int` or a `u64`.
    Number(ArithType),
    /// A truth value, which is also the result of a measurement.
    Bool,
}

/// Name the type of the elements of an array.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ArrayElement {
    /// A linear quantum value, which `array.take` and `array.set` move.
    Scalar(QubitType),
    /// A classical value, which `array.get` copies.
    Primitive(PrimitiveType),
}

impl PrimitiveType {
    /// Return the type of one value.
    pub fn ty(self) -> SquinType {
        match self {
            PrimitiveType::Number(ty) => SquinType::Number(ty),
            PrimitiveType::Bool => SquinType::Bool,
        }
    }

    /// Return the primitive type of values of type `ty`, or `None` if `ty` is no primitive.
    pub fn of(ty: SquinType) -> Option<Self> {
        match ty {
            SquinType::Number(ty) => Some(PrimitiveType::Number(ty)),
            SquinType::Bool => Some(PrimitiveType::Bool),
            _ => None,
        }
    }
}

impl ArrayElement {
    /// Hold the element type of a register.
    pub const QUBIT: Self = ArrayElement::Scalar(QubitType);

    /// Return the type of one element.
    pub fn ty(self) -> SquinType {
        match self {
            ArrayElement::Scalar(QubitType) => SquinType::Qubit,
            ArrayElement::Primitive(primitive) => primitive.ty(),
        }
    }

    /// Return the primitive type if the element is classical.
    pub fn primitive(self) -> Option<PrimitiveType> {
        match self {
            ArrayElement::Primitive(primitive) => Some(primitive),
            ArrayElement::Scalar(_) => None,
        }
    }
}

impl From<PrimitiveType> for ArrayElement {
    fn from(primitive: PrimitiveType) -> Self {
        ArrayElement::Primitive(primitive)
    }
}

impl fmt::Display for PrimitiveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.ty())
    }
}

impl fmt::Display for ArrayElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.ty())
    }
}
