//! Check the types of the measurement statements.

use super::{TypeCheck, Typed};
use crate::ir::dialects::measurement::{IsLost, IsOne, IsZero, MeasurementOp};
use crate::ir::types::SquinType;

delegate!(MeasurementOp {
    IsZero,
    IsOne,
    IsLost
});

/// Check that a read of a result takes a `MeasurementResult` and gives a `Bool`.
macro_rules! reads {
    ($($statement:ty),+) => {$(
        impl Typed for $statement {
            fn check<C: TypeCheck>(&self, typing: &mut C) {
                typing.expect(self.result, SquinType::MeasurementResult);
                typing.expect(self.answer, SquinType::Bool);
            }
        }
    )+};
}

reads!(IsZero, IsOne, IsLost);
