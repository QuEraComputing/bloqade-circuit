//! Check the types of the register statements.

use super::{TypeCheck, Typed};
use crate::ir::dialects::register::{
    AllocRegister, FreeRegister, LengthOf, MeasureRegister, Pack, RegisterOp,
};
use crate::ir::types::{PrimitiveType, SquinType};
use kirin_arith::ArithType;

delegate!(RegisterOp {
    AllocRegister,
    FreeRegister,
    Pack,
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
