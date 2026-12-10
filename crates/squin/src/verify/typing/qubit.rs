//! Check the types of the qubit statements.

use super::{TypeCheck, Typed};
use crate::ir::dialects::qubit::{Alloc, Free, Measure, QubitOp, Reset};
use crate::ir::types::SquinType;

delegate!(QubitOp {
    Alloc,
    Free,
    Measure,
    Reset
});

impl Typed for Alloc {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.qubit, SquinType::Qubit);
    }
}

impl Typed for Free {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.qubit, SquinType::Qubit);
    }
}

impl Typed for Measure {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.qubit, SquinType::Qubit);
        typing.expect(self.result, SquinType::Bool);
    }
}

impl Typed for Reset {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.qubit, SquinType::Qubit);
        typing.expect(self.qubit_out, SquinType::Qubit);
    }
}
