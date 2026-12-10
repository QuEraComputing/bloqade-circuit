//! Check the types of the array statements.

use kirin::prelude::SSAValue;

use super::{TypeCheck, Typed};
use crate::ir::dialects::array::{And, ArrayOp, Get, Set, Splat, Take};
use crate::ir::types::{ArrayElement, ArrayType, PrimitiveType, SquinType};

delegate!(ArrayOp {
    Splat,
    Get,
    Take,
    Set,
    And
});

/// Require a constant `index` to name an element of an array of length `len`.
fn within<C: TypeCheck>(typing: &mut C, index: SSAValue, n: usize) {
    typing.index(index);
    if let Some(i) = typing.integer_constant(index)
        && !usize::try_from(i).is_ok_and(|i| i < n)
    {
        typing.fail(
            index,
            format!("an index below the array length {n}, found {i}"),
        );
    }
}

/// Require the element type of `typ` to be a primitive, because the statement copies an element.
fn classical<C: TypeCheck>(typing: &mut C, typ: ArrayType, result: SSAValue) -> bool {
    let copyable = typ.element.primitive().is_some();
    if !copyable {
        typing.fail(result, "a classical element. Move a qubit with array.take");
    }
    copyable
}

impl Typed for Splat {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        if classical(typing, self.typ, self.result.into()) {
            typing.expect(self.value, self.typ.element.ty());
        }
        typing.exact(self.result, SquinType::Array(self.typ));
    }
}

impl Typed for Get {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.vector, SquinType::Array(self.typ));
        within(typing, self.index, self.typ.len);
        if classical(typing, self.typ, self.result.into()) {
            typing.exact(self.result, self.typ.element.ty());
        }
    }
}

/// Check that the array holds qubits and that the results are the array and one qubit.
impl Typed for Take {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.vector, SquinType::Array(self.typ));
        within(typing, self.index, self.typ.len);
        if !matches!(self.typ.element, ArrayElement::Scalar(_)) {
            typing.fail(
                self.result,
                "a qubit. Copy a classical element with array.get",
            );
        }
        typing.exact(self.array_out, SquinType::Array(self.typ));
        typing.exact(self.result, self.typ.element.ty());
    }
}

impl Typed for Set {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.vector, SquinType::Array(self.typ));
        within(typing, self.index, self.typ.len);
        typing.expect(self.value, self.typ.element.ty());
        typing.exact(self.result, SquinType::Array(self.typ));
    }
}

impl Typed for And {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let ty = SquinType::array(PrimitiveType::Bool, self.len);
        typing.exact(self.lhs, ty);
        typing.exact(self.rhs, ty);
        typing.exact(self.result, ty);
    }
}
