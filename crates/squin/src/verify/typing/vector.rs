//! Check the types of the vector statements.

use kirin::prelude::SSAValue;

use super::{TypeCheck, Typed};
use crate::ir::dialects::vector::{Get, Len, New, Set, ToMask, VectorOp};
use crate::ir::types::{PrimitiveType, SquinType, VectorType};

delegate!(VectorOp {
    New,
    ToMask,
    Len,
    Get,
    Set
});

/// Require the element type of `typ` to be classical, because a vector copies its elements.
fn classical<C: TypeCheck>(typing: &mut C, typ: VectorType, result: SSAValue) -> bool {
    let copyable = !typ.element.ty().is_linear();
    if !copyable {
        typing.fail(result, "a vector of classical elements");
    }
    copyable
}

impl Typed for New {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        if classical(typing, self.typ, self.result.into()) {
            typing.each(self.values.iter().copied(), self.typ.element.ty());
        }
        typing.exact(self.result, SquinType::Vector(self.typ));
    }
}

/// Check that the indices form a vector of `u64` values and that the result is a `Bool` array of length `len`.
impl Typed for ToMask {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        match typing.ty(self.indices) {
            SquinType::Vector(VectorType {
                element: PrimitiveType::Number(kirin_arith::ArithType::U64),
            }) => {}
            _ => typing.fail(self.indices, "a vector of u64 indices"),
        }
        let mask = SquinType::array(PrimitiveType::Bool, self.len);
        typing.exact(self.result, mask);
    }
}

impl Typed for Len {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.vector, SquinType::Vector(self.typ));
        typing.index(self.result);
    }
}

impl Typed for Get {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.vector, SquinType::Vector(self.typ));
        typing.index(self.index);
        if classical(typing, self.typ, self.result.into()) {
            typing.exact(self.result, self.typ.element.ty());
        }
    }
}

impl Typed for Set {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.vector, SquinType::Vector(self.typ));
        typing.index(self.index);
        typing.expect(self.value, self.typ.element.ty());
        typing.exact(self.result, SquinType::Vector(self.typ));
    }
}
