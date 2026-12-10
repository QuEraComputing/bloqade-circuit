//! Define the vector dialect: the statements on vectors of classical values.
//!
//! The statements follow the vector dialect of bloqade-qec. A vector has a
//! length that only the run time knows, and every statement is pure.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names, clippy::clone_on_copy)]

use kirin::prelude::*;
use kirin_arith::ArithType;
use kirin_interpreter::Interpretable;

use crate::ir::macros::{delegate, no_threads};
use crate::ir::types::{PrimitiveType, SquinType, VectorType};

/// Return a vector of `values` in operand order.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "vector.new({values}):{typ} -> {result:type}")]
pub struct New {
    pub typ: VectorType,
    pub values: Vec<SSAValue>,
    #[kirin(type = SquinType::Vector(typ.clone()))]
    pub result: ResultValue,
}

/// Return the `Bool` array of length `len` that is true at each index in `indices`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "vector.to_mask({indices}, len={len}) -> {result:type}")]
pub struct ToMask {
    pub len: usize,
    pub indices: SSAValue,
    #[kirin(type = SquinType::array(PrimitiveType::Bool, len.clone()))]
    pub result: ResultValue,
}

/// Return the number of elements of `vector`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "vector.len({vector}):{typ} -> {result:type}")]
pub struct Len {
    pub typ: VectorType,
    pub vector: SSAValue,
    #[kirin(type = SquinType::Number(ArithType::U64))]
    pub result: ResultValue,
}

/// Return the element of `vector` at `index`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "vector.get({vector}, {index}):{typ} -> {result:type}")]
pub struct Get {
    pub typ: VectorType,
    pub vector: SSAValue,
    #[kirin(type = SquinType::Number(ArithType::U64))]
    pub index: SSAValue,
    #[kirin(type = typ.element.ty())]
    pub result: ResultValue,
}

/// Return `vector` with `value` at `index`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "vector.set({vector}, {index}, {value}):{typ} -> {result:type}")]
pub struct Set {
    pub typ: VectorType,
    pub vector: SSAValue,
    #[kirin(type = SquinType::Number(ArithType::U64))]
    pub index: SSAValue,
    pub value: SSAValue,
    #[kirin(type = SquinType::Vector(typ.clone()))]
    pub result: ResultValue,
}

/// Hold one statement of the vector dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(pure, builders, type = SquinType)]
pub enum VectorOp {
    New(New),
    ToMask(ToMask),
    Len(Len),
    Get(Get),
    Set(Set),
}

no_threads!(New, ToMask, Len, Get, Set);

delegate!(VectorOp {
    New,
    ToMask,
    Len,
    Get,
    Set
});
