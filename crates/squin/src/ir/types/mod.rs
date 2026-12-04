//! Define the type lattice of squin.

mod element;
mod length;
mod scalar;
mod shape;
mod squin_type;
mod tensor;
mod text;
mod tuple;

pub use element::Element;
pub use kirin_arith::{ArithType, ArithValue};
pub use length::Length;
pub use scalar::Scalar;
pub use shape::Shape;
pub use squin_type::SquinType;
pub use tensor::TensorType;
pub use tuple::Tuple;
