//! Define the tensor dialect: the statements that build, read and update tensors.
//!
//! `tensor.new`, `tensor.get`, `tensor.set`, `tensor.len` and
//! `tensor.offset` work on tensors of classical values. `tensor.update` runs
//! a graph on selected cells of a tensor of any element, wires included. The
//! `register` dialect holds the statements that only a wire tensor needs.

#![allow(clippy::redundant_field_names)]

mod access;
mod text;

use kirin::prelude::*;
use kirin_interpreter::Interpretable;

pub use access::{Get, Len, New, Offset, Set};

use crate::ir::macros::delegate;
use crate::ir::traits::Threads;
use crate::ir::types::{Shape, SquinType};

/// Run the body on the selected cells and store each yield at its input position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
pub struct TensorUpdate {
    pub tensor: SSAValue,
    /// Store each cell's coordinates in axis order so Kirin can visit every operand.
    pub indices: Vec<SSAValue>,
    /// Older updates use a single flat offset for each cell.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    #[kirin(default)]
    pub shape: Option<Shape>,
    pub body: DiGraph,
    pub result: ResultValue,
}

impl TensorUpdate {
    /// Construct an update with one coordinate per axis in each cell.
    pub fn from_cells(
        tensor: SSAValue,
        shape: Shape,
        cells: Vec<Vec<SSAValue>>,
        body: DiGraph,
        result: ResultValue,
    ) -> Result<Self, String> {
        let rank = shape.dimensions().len();
        if cells.iter().any(|cell| cell.len() != rank) {
            return Err(format!(
                "Each cell needs {rank} coordinates for tensor shape {shape}."
            ));
        }
        Ok(Self {
            tensor,
            indices: cells.into_iter().flatten().collect(),
            shape: Some(shape),
            body,
            result,
        })
    }

    pub fn cells(&self) -> std::slice::Chunks<'_, SSAValue> {
        self.indices
            .chunks(self.shape.map_or(1, |shape| shape.dimensions().len()))
    }
}

impl Threads for TensorUpdate {}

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
