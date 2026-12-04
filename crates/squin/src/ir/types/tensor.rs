use super::{Element, Shape, SquinType};

/// Describe a tensor by its element type, its shape and the number of outstanding borrows.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TensorType<T> {
    pub element: T,
    pub shape: Shape,
    pub lent: u32,
}

impl<T> TensorType<T> {
    pub fn new(element: T, shape: impl Into<Shape>) -> Self {
        Self {
            element,
            shape: shape.into(),
            lent: 0,
        }
    }
}

impl SquinType {
    pub fn tensor(element: Element, shape: impl Into<Shape>) -> Self {
        Self::Tensor(TensorType::new(element, shape))
    }

    pub fn wire_tensor(shape: impl Into<Shape>, lent: u32) -> Self {
        Self::Tensor(TensorType {
            element: Element::Wire,
            shape: shape.into(),
            lent,
        })
    }

    pub fn as_tensor(self) -> Option<TensorType<Element>> {
        match self {
            Self::Tensor(tensor) => Some(tensor),
            _ => None,
        }
    }
}
