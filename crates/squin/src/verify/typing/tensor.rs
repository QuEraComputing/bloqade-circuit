//! Check the types of the tensor statements.

use std::collections::HashSet;

use kirin::prelude::SSAValue;
use kirin_arith::ArithType;

use super::{TypeCheck, Typed};
use crate::ir::dialects::tensor::{Get, Len, New, Offset, Set, TensorOp, TensorUpdate};
use crate::ir::types::{Element, Length, SquinType, TensorType};

delegate!(TensorOp {
    New,
    Get,
    Set,
    Len,
    Offset,
    Update
});

/// Return the element type of the classical tensor `value`, and record a violation if `value` is no such tensor.
fn element<C: TypeCheck>(typing: &mut C, value: SSAValue) -> Option<Element> {
    match typing.ty(value) {
        SquinType::Tensor(TensorType {
            element, lent: 0, ..
        }) if !element.ty().is_linear() => Some(element),
        _ => {
            typing.fail(value, "a classical tensor");
            None
        }
    }
}

/// Check that each value fits the element type and that the tensor has one element for each value.
impl Typed for New {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let Some(element) = element(typing, self.tensor.into()) else {
            return;
        };
        typing.each(self.values.iter().copied(), element.ty());
        if let Some(tensor) = typing.ty(self.tensor.into()).as_tensor()
            && !tensor.shape.accepts_size(self.values.len() as u64)
        {
            typing.fail(self.tensor, "a tensor with one position per input value");
        }
    }
}

impl Typed for Get {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.index, SquinType::Number(ArithType::I64));
        if let Some(element) = element(typing, self.tensor) {
            typing.exact(self.element, element.ty());
        }
    }
}

/// Check that the value fits the element type and that the new tensor has the type of the old one.
impl Typed for Set {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.index, SquinType::Number(ArithType::I64));
        if let Some(element) = element(typing, self.tensor) {
            typing.expect(self.value, element.ty());
            typing.exact(self.tensor_out, typing.ty(self.tensor));
        }
    }
}

impl Typed for Len {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        element(typing, self.tensor);
        typing.expect(self.length, SquinType::Number(ArithType::I64));
    }
}

impl Typed for Offset {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let integer = SquinType::Number(ArithType::I64);
        typing.arity(self.shape.dimensions().len(), self.indices.len());
        typing.each(self.indices.iter().copied(), integer);
        typing.exact(self.result, integer);
        if self.shape.index_limit().is_none() {
            typing.fail(
                self.result,
                "an offset into a known shape that fits an i64 index",
            );
        }
    }
}

impl Typed for TensorUpdate {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let ty = typing.ty(self.tensor);
        typing.exact(self.result, ty);
        let Some(tensor) = ty.as_tensor() else {
            return typing.fail(self.tensor, "a tensor");
        };
        if tensor.lent != 0 {
            typing.fail(self.tensor, "a tensor with all its elements in place");
        }
        let shape = self.shape;
        if shape != tensor.shape || shape.index_limit().is_none() {
            typing.fail(
                self.tensor,
                "the declared coordinate shape with known dimensions that fit an integer index",
            );
            return;
        }
        let mut seen = HashSet::new();
        for cell in self.cells() {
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
                typing.fail(self.tensor, "distinct cells in a tensor update");
            }
        }
        let count = self.cells().len();
        // The compiler cannot prove that two run-time cells of a wire tensor differ.
        let known = |c: &SSAValue| typing.integer_constant(*c).is_some();
        if tensor.element.ty().is_linear() && count > 1 && !self.indices.iter().all(known) {
            typing.fail(
                self.tensor,
                "constant coordinates in an update of two or more wire cells",
            );
        }
        let extra = self.inputs.len();
        typing.arity(extra, self.outputs.len());
        typing.arity(count + extra, typing.edge_port_count(self.body));
        let element = tensor.element.ty();
        let outer: Vec<_> = self.inputs.iter().map(|input| typing.ty(*input)).collect();
        for (input, output) in self.inputs.iter().zip(&self.outputs) {
            typing.exact(*output, typing.ty(*input));
        }
        for values in [typing.ports(self.body), typing.graph_yields(self.body)] {
            typing.arity(count + extra, values.len());
            let expected = std::iter::repeat_n(element, count).chain(outer.iter().copied());
            for (value, ty) in values.into_iter().zip(expected) {
                typing.exact(value, ty);
            }
        }
    }
}
