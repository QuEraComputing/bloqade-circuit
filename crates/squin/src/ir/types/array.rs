//! Define the array type and the vector type.
//!
//! An array has a length that the type fixes, such as `Array[Qubit; 3]`. A
//! vector has a length that only the run time knows, such as `Vector[Int]`.

use super::{ArrayElement, PrimitiveType, SquinType};

/// Describe an array by its element type and its number of elements.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ArrayType {
    /// Hold the type of each element.
    pub element: ArrayElement,
    /// Hold the number of elements.
    pub len: usize,
}

/// Describe a vector of classical values by its element type.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VectorType {
    /// Hold the type of each element.
    pub element: PrimitiveType,
}

impl ArrayType {
    /// Return the type of an array of `len` values of the type `element`.
    pub fn new(element: ArrayElement, len: usize) -> Self {
        Self { element, len }
    }
}

impl SquinType {
    /// Return the type of an array of `len` values of the type `element`.
    pub fn array(element: impl Into<ArrayElement>, len: usize) -> Self {
        Self::Array(ArrayType::new(element.into(), len))
    }

    /// Return the type of a register of `len` qubits.
    pub fn register(len: usize) -> Self {
        Self::array(ArrayElement::QUBIT, len)
    }

    /// Return the array type if this type is an array.
    pub fn as_array(self) -> Option<ArrayType> {
        match self {
            Self::Array(array) => Some(array),
            _ => None,
        }
    }

    /// Check whether this type is an array of qubits.
    pub fn is_register(self) -> bool {
        matches!(
            self,
            Self::Array(ArrayType {
                element: ArrayElement::Scalar(_),
                ..
            })
        )
    }
}

impl std::fmt::Display for ArrayType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", SquinType::Array(*self))
    }
}

impl std::fmt::Display for VectorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", SquinType::Vector(*self))
    }
}

impl kirin::prelude::Placeholder for ArrayType {
    fn placeholder() -> Self {
        Self::new(ArrayElement::QUBIT, 0)
    }
}

impl kirin::prelude::Placeholder for VectorType {
    fn placeholder() -> Self {
        Self {
            element: PrimitiveType::Number(kirin_arith::ArithType::I64),
        }
    }
}
