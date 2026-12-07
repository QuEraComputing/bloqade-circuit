//! Define the register dialect: the statements on whole arrays of qubits.
//!
//! `tensor.update` reaches one element of a register. Every statement here
//! acts on the whole register.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

mod threads;

use kirin::prelude::*;
use kirin_arith::ArithType;
use kirin_interpreter::Interpretable;

use crate::ir::macros::delegate;
use crate::ir::types::{Length, SquinType};

/// Allocate `size` qubits in the zero state as one register.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$alloc_register {size} -> {register:type}")]
pub struct AllocRegister {
    pub size: SSAValue,
    pub register: ResultValue,
}

/// End the life of every qubit of `register`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$free_register {register}")]
pub struct FreeRegister {
    pub register: SSAValue,
}

/// Consume `wires` and form a register that holds them in operand order.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$pack {wires} -> {register:type}")]
pub struct Pack {
    pub wires: Vec<SSAValue>,
    #[kirin(type = SquinType::register(Length::Known(wires.len() as u64)))]
    pub register: ResultValue,
}

/// Divide `register` into the elements before `index` and the other elements.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$split {register}, {index} -> {before:type}, {after:type}")]
pub struct Split {
    pub register: SSAValue,
    pub index: SSAValue,
    pub before: ResultValue,
    pub after: ResultValue,
}

/// Consume two registers and form one register of `first` and then `second`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$join {first}, {second} -> {register:type}")]
pub struct Join {
    pub first: SSAValue,
    pub second: SSAValue,
    pub register: ResultValue,
}

/// Return `register` and the number of qubits that it holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$length {register} -> {register_out:type}")]
pub struct LengthOf {
    pub register: SSAValue,
    pub register_out: ResultValue,
    #[kirin(type = SquinType::Number(ArithType::I64))]
    pub length: ResultValue,
}

/// Measure every qubit of `register`.
///
/// The results come in element order.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$measure_register {register} -> {register_out:type}, {results:type}")]
pub struct MeasureRegister {
    pub register: SSAValue,
    pub register_out: ResultValue,
    pub results: ResultValue,
}

/// Hold one statement of the register dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(builders, type = SquinType)]
pub enum RegisterOp {
    AllocRegister(AllocRegister),
    FreeRegister(FreeRegister),
    Pack(Pack),
    Split(Split),
    Join(Join),
    LengthOf(LengthOf),
    MeasureRegister(MeasureRegister),
}

delegate!(RegisterOp {
    AllocRegister,
    FreeRegister,
    Pack,
    Split,
    Join,
    LengthOf,
    MeasureRegister,
});
