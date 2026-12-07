//! Define the tensor type and the constructors of tensor types.

use super::{Element, Shape, SquinType};

/// Describe a tensor by its element type, its shape and the number of outstanding borrows.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TensorType<T> {
    /// Hold the type of each element.
    pub element: T,
    /// Hold the length of each axis.
    pub shape: Shape,
    /// Count the elements that a register has lent and not yet received back.
    pub lent: u32,
}

impl<T> TensorType<T> {
    /// Return a tensor type with no open borrows.
    pub fn new(element: T, shape: impl Into<Shape>) -> Self {
        Self {
            element,
            shape: shape.into(),
            lent: 0,
        }
    }
}

impl SquinType {
    /// Return the type of a tensor of `element` values with no open borrows.
    pub fn tensor(element: Element, shape: impl Into<Shape>) -> Self {
        Self::Tensor(TensorType::new(element, shape))
    }

    /// Return the type of a register that has lent `lent` of its wires.
    pub fn wire_tensor(shape: impl Into<Shape>, lent: u32) -> Self {
        Self::Tensor(TensorType {
            element: Element::Wire,
            shape: shape.into(),
            lent,
        })
    }

    /// Return the tensor type if this type is a tensor.
    pub fn as_tensor(self) -> Option<TensorType<Element>> {
        match self {
            Self::Tensor(tensor) => Some(tensor),
            _ => None,
        }
    }
}
