//! Check the types of the register statements.

use super::{TypeCheck, Typed};
use crate::ir::dialects::register::{
    AllocRegister, FreeRegister, Join, LengthOf, MeasureRegister, Pack, RegisterOp, Split,
};
use crate::ir::types::{Element, Length, SquinType};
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

impl Typed for AllocRegister {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.size, SquinType::Number(ArithType::I64));
        typing.register(self.register);
        if let (Some(size), Some(tensor)) = (
            typing.integer_constant(self.size),
            typing.ty(self.register.into()).as_tensor(),
        ) && !u64::try_from(size).is_ok_and(|n| tensor.shape.accepts_size(n))
        {
            typing.fail(self.register, format!("a shape that holds {size} wires"));
        }
    }
}

impl Typed for FreeRegister {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.register(self.register);
    }
}

impl Typed for Pack {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.each(self.wires.iter().copied(), SquinType::Wire);
        typing.register(self.register);
        if let Some(tensor) = typing.ty(self.register.into()).as_tensor()
            && !tensor.shape.accepts_size(self.wires.len() as u64)
        {
            typing.fail(
                self.register,
                "a wire tensor with one position per input wire",
            );
        }
    }
}

impl Typed for Split {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.register(self.register);
        typing.expect(self.index, SquinType::Number(ArithType::I64));
        typing.register(self.before);
        typing.register(self.after);
        if let (Some(source), Some(index)) = (
            typing.ty(self.register).as_tensor(),
            typing.integer_constant(self.index),
        ) && let Length::Known(size) = source.shape.size()
        {
            let Ok(index) = u64::try_from(index) else {
                return typing.fail(self.index, "a nonnegative split index");
            };
            let Some(tail) = size.checked_sub(index) else {
                return typing.fail(self.index, "a split index within the tensor");
            };
            for (result, count) in [(self.before, index), (self.after, tail)] {
                if let Some(tensor) = typing.ty(result.into()).as_tensor()
                    && !tensor.shape.accepts_size(count)
                {
                    typing.fail(result, format!("a shape that holds {count} wires"));
                }
            }
        }
    }
}

impl Typed for Join {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.register(self.first);
        typing.register(self.second);
        typing.register(self.register);
        let inputs = [self.first, self.second].map(|input| {
            typing
                .ty(input)
                .as_tensor()
                .map(|tensor| tensor.shape.size())
        });
        if let [Some(Length::Known(first)), Some(Length::Known(second))] = inputs
            && let Some(result) = typing.ty(self.register.into()).as_tensor()
            && !first
                .checked_add(second)
                .is_some_and(|n| result.shape.accepts_size(n))
        {
            typing.fail(self.register, "a shape that holds every input wire");
        }
    }
}

impl Typed for LengthOf {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.register(self.register);
        typing.exact(self.register_out, typing.ty(self.register));
        typing.expect(self.length, SquinType::Number(ArithType::I64));
    }
}

impl Typed for MeasureRegister {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.register(self.register);
        typing.exact(self.register_out, typing.ty(self.register));
        if let Some(shape) = typing.register(self.register) {
            let element = Element::MeasurementResult;
            typing.exact(self.results, SquinType::tensor(element, shape));
        }
    }
}
