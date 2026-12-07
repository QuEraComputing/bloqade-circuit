//! Define `tensor.update`, which runs one graph on selected cells of one or more tensors.

use super::*;
use crate::ir::traits::{Pairs, Threads};
use crate::ir::types::Shape;

/// Describe the cells that an update selects from one of its tensors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Group {
    /// Hold the shape of the tensor, which gives each cell one coordinate per axis.
    pub shape: Shape,
    /// Count the cells that the update selects from the tensor.
    pub cells: usize,
}

/// Hold one group for each tensor of an update, in operand order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Groups(pub Vec<Group>);

/// Run the body on the selected cells and store each yield at its input position.
///
/// The body receives one edge port for each cell, first the cells of the
/// first tensor and then those of the next, and then one port for each of
/// `inputs`. It yields in the same order. Each tensor has one result in
/// `results`, and each extra input has one result in `outputs`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
pub struct TensorUpdate {
    pub tensors: Vec<SSAValue>,
    /// Store the coordinates of every cell in axis order, tensor by tensor, so Kirin can visit every operand.
    pub indices: Vec<SSAValue>,
    /// Give the shape and the cell count of each tensor.
    pub groups: Groups,
    /// Hold the extra operands, which become the edge ports after the cell ports.
    pub inputs: Vec<SSAValue>,
    pub body: DiGraph,
    pub results: Vec<ResultValue>,
    /// Hold the extra results, which take the yields after the cell yields.
    pub outputs: Vec<ResultValue>,
}

/// Name the cells of one tensor of an update.
#[derive(Debug, Clone)]
pub struct Selection<'a> {
    pub tensor: SSAValue,
    pub result: ResultValue,
    pub shape: Shape,
    /// Hold the coordinates of the selected cells in axis order.
    pub indices: &'a [SSAValue],
    /// Give the position of the first port and the first yield of these cells.
    pub first: usize,
}

impl Selection<'_> {
    /// Return the coordinates of each selected cell, one coordinate for each axis.
    pub fn cells(&self) -> std::slice::Chunks<'_, SSAValue> {
        self.indices.chunks(self.shape.dimensions().len().max(1))
    }

    /// Return the number of selected cells.
    pub fn count(&self) -> usize {
        self.indices.len() / self.shape.dimensions().len().max(1)
    }
}

impl TensorUpdate {
    /// Construct an update from one `(tensor, shape, cells)` entry per tensor.
    ///
    /// `extra` holds the extra operands and the extra results, which a body
    /// without outside wires leaves empty.
    pub fn from_cells(
        selected: Vec<(SSAValue, Shape, Vec<Vec<SSAValue>>)>,
        body: DiGraph,
        results: Vec<ResultValue>,
        extra: (Vec<SSAValue>, Vec<ResultValue>),
    ) -> Result<Self, String> {
        let (mut tensors, mut indices, mut groups) = (Vec::new(), Vec::new(), Vec::new());
        for (tensor, shape, cells) in selected {
            let rank = shape.dimensions().len();
            if cells.iter().any(|cell| cell.len() != rank) {
                return Err(format!(
                    "Each cell needs {rank} coordinates for tensor shape {shape}."
                ));
            }
            tensors.push(tensor);
            groups.push(Group {
                shape,
                cells: cells.len(),
            });
            indices.extend(cells.into_iter().flatten());
        }
        Ok(Self {
            tensors,
            indices,
            groups: Groups(groups),
            inputs: extra.0,
            body,
            results,
            outputs: extra.1,
        })
    }

    /// Return the selected cells of each tensor, in operand order.
    pub fn selections(&self) -> Vec<Selection<'_>> {
        let (mut first, mut start) = (0, 0);
        let parts = self.tensors.iter().zip(&self.results).zip(&self.groups.0);
        parts
            .map(|((tensor, result), group)| {
                let end =
                    (start + group.cells * group.shape.dimensions().len()).min(self.indices.len());
                let selection = Selection {
                    tensor: *tensor,
                    result: *result,
                    shape: group.shape,
                    indices: &self.indices[start.min(end)..end],
                    first,
                };
                first += group.cells;
                start = end;
                selection
            })
            .collect()
    }

    /// Return the number of selected cells of all tensors together.
    pub fn cell_count(&self) -> usize {
        self.groups.0.iter().map(|group| group.cells).sum()
    }
}

/// Pair each tensor with its result and each extra input with its extra result.
impl Threads for TensorUpdate {
    fn threads(&self) -> Pairs {
        let tensors = self
            .tensors
            .iter()
            .copied()
            .zip(self.results.iter().copied());
        let extra = self
            .inputs
            .iter()
            .copied()
            .zip(self.outputs.iter().copied());
        tensors.chain(extra).collect()
    }
}
