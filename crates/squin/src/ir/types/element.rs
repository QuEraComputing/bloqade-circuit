//! Define the element type of a tensor.

use std::fmt;

use kirin_arith::ArithType;

use super::SquinType;

/// Name the scalar values that a Squin tensor can hold.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Element {
    Wire,
    /// A number of Kirin's arithmetic dialect, such as an `Int` or a `Float`.
    Number(ArithType),
    /// A truth value.
    Bool,
    /// The result of one measurement.
    MeasurementResult,
}

impl Element {
    /// Return the type of one element.
    pub fn ty(self) -> SquinType {
        match self {
            Element::Wire => SquinType::Wire,
            Element::Number(ty) => SquinType::Number(ty),
            Element::Bool => SquinType::Bool,
            Element::MeasurementResult => SquinType::MeasurementResult,
        }
    }

    /// Return the element type for values of type `ty`, or `None` if a tensor cannot hold them.
    pub fn of(ty: SquinType) -> Option<Self> {
        match ty {
            SquinType::Wire => Some(Element::Wire),
            SquinType::Number(ty) => Some(Element::Number(ty)),
            SquinType::Bool => Some(Element::Bool),
            SquinType::MeasurementResult => Some(Element::MeasurementResult),
            _ => None,
        }
    }
}

impl fmt::Display for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.ty())
    }
}
