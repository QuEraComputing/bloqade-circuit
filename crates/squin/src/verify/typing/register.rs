//! Check the types of the register statements.

use super::{TypeCheck, Typed};
use crate::ir::dialects::register::{
    AllocRegister, FreeRegister, Join, LengthOf, MeasureRegister, Pack, RegisterOp, Split,
};
use crate::ir::types::{PrimitiveType, SquinType};
use kirin_arith::ArithType;

delegate!(RegisterOp {
    AllocRegister,
    FreeRegister,
    Pack,
    Split,
    Join,
    LengthOf,
    MeasureRegister,
});

/// Require the register `result` to hold `count` qubits.
fn holds<C: TypeCheck>(typing: &mut C, result: impl Into<kirin::prelude::SSAValue>, count: usize) {
    let result = result.into();
    if typing.register(result).is_some_and(|len| len != count) {
        typing.fail(result, format!("a register of {count} qubits"));
    }
}

impl Typed for AllocRegister {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        holds(typing, self.register, self.size);
    }
}

impl Typed for FreeRegister {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.register(self.register);
    }
}

impl Typed for Pack {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.each(self.qubits.iter().copied(), SquinType::Qubit);
        holds(typing, self.register, self.qubits.len());
    }
}

impl Typed for Split {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let Some(size) = typing.register(self.register) else {
            return;
        };
        if self.index > size {
            typing.fail(self.register, format!("a register of at least {} qubits", self.index));
            return;
        }
        holds(typing, self.before, self.index);
        holds(typing, self.after, size - self.index);
    }
}

impl Typed for Join {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let inputs = [self.first, self.second].map(|input| typing.register(input));
        if let [Some(first), Some(second)] = inputs {
            holds(typing, self.register, first + second);
        } else {
            typing.register(self.register);
        }
    }
}

impl Typed for LengthOf {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.register(self.register);
        typing.exact(self.register_out, typing.ty(self.register));
        typing.exact(self.length, SquinType::Number(ArithType::U64));
    }
}

/// Check that the results are the register and one measurement result for each qubit.
impl Typed for MeasureRegister {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        if let Some(len) = typing.register(self.register) {
            let results = SquinType::array(PrimitiveType::Bool, len);
            typing.exact(self.results, results);
        }
    }
}
