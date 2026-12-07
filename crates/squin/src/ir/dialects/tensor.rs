//! Define the tensor dialect: the statements that build, read and update tensors.
//!
//! `tensor.new`, `tensor.get`, `tensor.set`, `tensor.len` and
//! `tensor.offset` work on tensors of classical values. `tensor.update` runs
//! a graph on selected cells of one or more tensors of any element, wires
//! included. The
//! `register` dialect holds the statements that only a wire tensor needs.

#![allow(clippy::redundant_field_names)]

mod access;
mod text;
mod update;

use kirin::prelude::*;
use kirin_interpreter::Interpretable;

pub use access::{Get, Len, New, Offset, Set};
pub use update::{Group, Groups, Selection, TensorUpdate};

use crate::ir::macros::delegate;
use crate::ir::types::SquinType;

/// Hold one statement of the tensor dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(builders, type = SquinType)]
pub enum TensorOp {
    New(New),
    Get(Get),
    Set(Set),
    Len(Len),
    Offset(Offset),
    Update(TensorUpdate),
}

delegate!(TensorOp {
    New,
    Get,
    Set,
    Len,
    Offset,
    Update
});
