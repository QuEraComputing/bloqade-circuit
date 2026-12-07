//! Check the types of the tensor statements.

use kirin::prelude::SSAValue;
use kirin_arith::ArithType;

use super::{TypeCheck, Typed};
use crate::ir::dialects::tensor::{Get, Len, New, Offset, Set, TensorOp};
use crate::ir::types::{Element, SquinType, TensorType};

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
        SquinType::Tensor(TensorType { element, .. }) if !element.ty().is_linear() => Some(element),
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
