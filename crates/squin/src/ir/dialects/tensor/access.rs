//! Define the statements that build and read tensors of classical values.
//!
//! A classical tensor never changes. `tensor.set` returns a new tensor with
//! one element replaced, so every statement here is pure.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;
use kirin_arith::ArithType;

use crate::ir::dialects::register::Pack;
use crate::ir::macros::plain;
use crate::ir::traits::Threads;
use crate::ir::types::{Element, Length, Shape, SquinType};

/// Form an array that holds `values` in operand order.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$tensor.new {values} -> {array:type}")]
pub struct New {
    pub values: Vec<SSAValue>,
    pub array: ResultValue,
}

/// Return the element of `array` at `index`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$tensor.get {array}, {index} -> {element:type}")]
pub struct Get {
    pub array: SSAValue,
    pub index: SSAValue,
    pub element: ResultValue,
}

/// Return a copy of `array` whose element at `index` is `value`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$tensor.set {array}, {index}, {value} -> {array_out:type}")]
pub struct Set {
    pub array: SSAValue,
    pub index: SSAValue,
    pub value: SSAValue,
    pub array_out: ResultValue,
}

/// Return the number of elements of `array`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$tensor.len {array}")]
pub struct Len {
    pub array: SSAValue,
    #[kirin(type = SquinType::Number(ArithType::I64))]
    pub length: ResultValue,
}

/// Compute a row-major offset. An invalid coordinate gives the element count.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$tensor.offset ({shape}) ({indices})")]
pub struct Offset {
    pub shape: Shape,
    pub indices: Vec<SSAValue>,
    #[kirin(type = SquinType::Number(ArithType::I64))]
    pub result: ResultValue,
}

impl New {
    /// Build a rank-one tensor from its elements in order.
    pub fn build(
        builder: &mut BuilderStageInfo<crate::ir::Squin>,
        values: Vec<SSAValue>,
        element: Element,
    ) -> (Statement, ResultValue) {
        let len = Length::Known(values.len() as u64);
        Self::build_shaped(builder, values, element, len.into())
            .expect("The inferred length equals the input count.")
    }

    /// Build a tensor from flat values. A wire tensor consumes its wires with a pack statement.
    pub fn build_shaped(
        builder: &mut BuilderStageInfo<crate::ir::Squin>,
        values: Vec<SSAValue>,
        element: Element,
        shape: Shape,
    ) -> Result<(Statement, ResultValue), &'static str> {
        if !shape.accepts_size(values.len() as u64) {
            return Err("The tensor shape must hold one element per input.");
        }
        let (id, result) = match element {
            Element::Wire => {
                let pack = Pack::new(builder, values);
                (pack.id, pack.register)
            }
            _ => {
                let array = New::new(builder, values);
                (array.id, array.array)
            }
        };
        builder.ssa_arena_mut()[SSAValue::from(result)].set_ty(SquinType::tensor(element, shape));
        Ok((id, result))
    }
}

plain!(Threads, for New, Get, Set, Len, Offset);
