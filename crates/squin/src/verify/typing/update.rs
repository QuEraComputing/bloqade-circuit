//! Check the types of `tensor.update`, whose graph receives cells of one or more tensors.

use std::collections::HashSet;

use kirin::prelude::SSAValue;
use kirin_arith::ArithType;

use super::{TypeCheck, Typed};
use crate::ir::dialects::tensor::{Selection, TensorUpdate};
use crate::ir::types::{Length, SquinType};

impl Typed for TensorUpdate {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let count = self.tensors.len();
        typing.arity(count, self.results.len());
        let mut tensors = HashSet::new();
        for tensor in &self.tensors {
            // A second entry for one tensor would copy a linear value.
            if !tensors.insert(*tensor) {
                typing.fail(*tensor, "distinct tensors in a tensor update");
            }
        }
        let mut expected = Vec::new();
        for selection in self.selections() {
            let element = cells(typing, &selection);
            expected.extend(std::iter::repeat_n(element, selection.count()));
        }
        let extra = self.inputs.len();
        typing.arity(extra, self.outputs.len());
        for (input, output) in self.inputs.iter().zip(&self.outputs) {
            typing.exact(*output, typing.ty(*input));
        }
        expected.extend(self.inputs.iter().map(|input| Some(typing.ty(*input))));
        let ports = expected.len();
        typing.arity(ports, typing.edge_port_count(self.body));
        for values in [typing.ports(self.body), typing.graph_yields(self.body)] {
            typing.arity(ports, values.len());
            for (value, ty) in values.into_iter().zip(&expected) {
                if let Some(ty) = ty {
                    typing.exact(value, *ty);
                }
            }
        }
    }
}

/// Check the tensor, the result and the cells of one selection, and return the element type of its ports.
///
/// The result is `None` if the tensor has no usable type, so the ports get no check.
fn cells<C: TypeCheck>(typing: &mut C, selection: &Selection<'_>) -> Option<SquinType> {
    let ty = typing.ty(selection.tensor);
    typing.exact(selection.result, ty);
    let Some(tensor) = ty.as_tensor() else {
        typing.fail(selection.tensor, "a tensor");
        return None;
    };
    let shape = selection.shape;
    if shape != tensor.shape || shape.index_limit().is_none() {
        typing.fail(
            selection.tensor,
            "the declared coordinate shape with known dimensions that fit an integer index",
        );
        return None;
    }
    let mut seen = HashSet::new();
    for cell in selection.cells() {
        typing.arity(shape.dimensions().len(), cell.len());
        let mut key = Vec::new();
        for (axis, (&coordinate, &dim)) in cell.iter().zip(shape.dimensions()).enumerate() {
            typing.exact(coordinate, SquinType::Number(ArithType::I64));
            let value = typing.integer_constant(coordinate);
            if let (Some(i), Length::Known(n)) = (value, dim)
                && !u64::try_from(i).is_ok_and(|i| i < n)
            {
                typing.fail(
                    coordinate,
                    format!("a coordinate within axis {axis} of length {n}, found {i}"),
                );
            }
            key.push(value.ok_or(coordinate));
        }
        if !seen.insert(key) {
            typing.fail(selection.tensor, "distinct cells in a tensor update");
        }
    }
    // The compiler cannot prove that two run-time cells of a wire tensor differ.
    let known = |c: &SSAValue| typing.integer_constant(*c).is_some();
    let element = tensor.element.ty();
    if element.is_linear() && selection.count() > 1 && !selection.indices.iter().all(known) {
        typing.fail(
            selection.tensor,
            "constant coordinates in an update of two or more wire cells",
        );
    }
    Some(element)
}
