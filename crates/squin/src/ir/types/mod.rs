//! Define the type lattice of squin.

mod array;
mod basis;
mod element;
mod scalar;
mod squin_type;
mod text;
mod tuple;

pub use array::{ArrayType, VectorType};
pub use basis::Basis;
pub use element::{ArrayElement, PrimitiveType, QubitType};
pub use kirin_arith::{ArithType, ArithValue};
pub use scalar::Scalar;
pub use squin_type::SquinType;
pub use tuple::Tuple;
