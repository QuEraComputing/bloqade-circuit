//! Define the tensor type and the constructors of tensor types.

use super::{Element, Shape, SquinType};

/// Describe a tensor by its element type and its shape.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TensorType<T> {
    /// Hold the type of each element.
    pub element: T,
    /// Hold the length of each axis.
    pub shape: Shape,
}

impl<T> TensorType<T> {
    /// Return a tensor type of `element` values with the shape `shape`.
    pub fn new(element: T, shape: impl Into<Shape>) -> Self {
        Self {
            element,
            shape: shape.into(),
        }
    }
}

impl SquinType {
    /// Return the type of a tensor of `element` values.
    pub fn tensor(element: Element, shape: impl Into<Shape>) -> Self {
        Self::Tensor(TensorType::new(element, shape))
    }

    /// Return the tensor type if this type is a tensor.
    pub fn as_tensor(self) -> Option<TensorType<Element>> {
        match self {
            Self::Tensor(tensor) => Some(tensor),
            _ => None,
        }
    }
}
