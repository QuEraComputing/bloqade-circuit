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
use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::{Shape, SquinType};

/// Run the body on the selected cells and store each yield at its input position.
///
/// The body receives one edge port for each cell and then one for each of
/// `inputs`. It yields one value for each cell and then one for each of
/// `outputs`, so an outside wire such as an ancilla can join the body.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
pub struct TensorUpdate {
    pub tensor: SSAValue,
    /// Store each cell's coordinates in axis order so Kirin can visit every operand.
    pub indices: Vec<SSAValue>,
    /// Give the number of coordinates of each cell, one for each axis.
    pub shape: Shape,
    /// Hold the extra operands, which become the edge ports after the cell ports.
    pub inputs: Vec<SSAValue>,
    pub body: DiGraph,
    pub result: ResultValue,
    /// Hold the extra results, which take the yields after the cell yields.
    pub outputs: Vec<ResultValue>,
}

impl TensorUpdate {
    /// Construct an update with one coordinate per axis in each cell.
    ///
    /// `extra` holds the extra operands and the extra results, which a body
    /// without outside wires leaves empty.
    pub fn from_cells(
        tensor: SSAValue,
        shape: Shape,
        cells: Vec<Vec<SSAValue>>,
        body: DiGraph,
        result: ResultValue,
        extra: (Vec<SSAValue>, Vec<ResultValue>),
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
            shape,
            inputs: extra.0,
            body,
            result,
            outputs: extra.1,
        })
    }

    /// Return the coordinates of each selected cell, one coordinate for each axis.
    pub fn cells(&self) -> std::slice::Chunks<'_, SSAValue> {
        self.indices.chunks(self.shape.dimensions().len())
    }
}

/// Pair the tensor with its result and each extra input with its extra result.
impl Threads for TensorUpdate {
    fn threads(&self) -> Pairs {
        let extra = self
            .inputs
            .iter()
            .copied()
            .zip(self.outputs.iter().copied());
        std::iter::once((self.tensor, self.result))
            .chain(extra)
            .collect()
    }
}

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
