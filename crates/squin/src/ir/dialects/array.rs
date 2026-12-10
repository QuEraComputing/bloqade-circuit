//! Define the array dialect: the statements that build, read and change arrays.
//!
//! The statements follow the array dialect of bloqade-qec. Every statement is
//! pure: it returns a new array and leaves its operands as they are. As in
//! qec, the array operand is named `vector`, and an index is a `u64`.
//! `array.get` copies a classical element. A qubit is linear, so a program
//! moves it out with `array.take`, which returns the array with a hole at the
//! index, and moves it back with `array.set`, which fills the hole.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names, clippy::clone_on_copy)]

use kirin::prelude::*;
use kirin_arith::ArithType;
use kirin_interpreter::Interpretable;
use smallvec::smallvec;

use crate::ir::macros::{delegate, no_threads};
use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::{ArrayType, PrimitiveType, SquinType};

/// Return an array of `typ.len` copies of the classical `value`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$array.splat({value}):{typ} -> {result:type}")]
pub struct Splat {
    pub typ: ArrayType,
    pub value: SSAValue,
    #[kirin(type = SquinType::Array(typ.clone()))]
    pub result: ResultValue,
}

/// Return a copy of the classical element of the array `vector` at `index`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$array.get({vector}, {index}):{typ} -> {result:type}")]
pub struct Get {
    pub typ: ArrayType,
    pub vector: SSAValue,
    #[kirin(type = SquinType::Number(ArithType::U64))]
    pub index: SSAValue,
    #[kirin(type = typ.element.ty())]
    pub result: ResultValue,
}

/// Move the qubit at `index` out of the array `vector`, and return the array with a hole at `index` and the qubit.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$array.take({vector}, {index}):{typ} -> {array_out:type}, {result:type}")]
pub struct Take {
    pub typ: ArrayType,
    pub vector: SSAValue,
    #[kirin(type = SquinType::Number(ArithType::U64))]
    pub index: SSAValue,
    #[kirin(type = SquinType::Array(typ.clone()))]
    pub array_out: ResultValue,
    #[kirin(type = typ.element.ty())]
    pub result: ResultValue,
}

/// Return the array `vector` with `value` at `index`.
///
/// For a qubit array, the slot at `index` must be a hole that `array.take` left.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$array.set({vector}, {index}, {value}):{typ} -> {result:type}")]
pub struct Set {
    pub typ: ArrayType,
    pub vector: SSAValue,
    #[kirin(type = SquinType::Number(ArithType::U64))]
    pub index: SSAValue,
    pub value: SSAValue,
    #[kirin(type = SquinType::Array(typ.clone()))]
    pub result: ResultValue,
}

/// Return the element-wise `and` of two `Bool` arrays of length `len`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$array.and({lhs}, {rhs}, len={len}) -> {result:type}")]
pub struct And {
    pub len: usize,
    pub lhs: SSAValue,
    pub rhs: SSAValue,
    #[kirin(type = SquinType::array(PrimitiveType::Bool, len.clone()))]
    pub result: ResultValue,
}

/// Hold one statement of the array dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(pure, builders, type = SquinType)]
pub enum ArrayOp {
    Splat(Splat),
    Get(Get),
    Take(Take),
    Set(Set),
    And(And),
}

no_threads!(Splat, Get, And);

/// Pair the array with the array that has the hole. The qubit result starts a new qubit.
impl Threads for Take {
    fn threads(&self) -> Pairs {
        smallvec![(self.vector, self.array_out)]
    }
}

/// Pair the array with the array that has the value in place.
impl Threads for Set {
    fn threads(&self) -> Pairs {
        smallvec![(self.vector, self.result)]
    }
}

delegate!(ArrayOp {
    Splat,
    Get,
    Take,
    Set,
    And
});
