//! State the types of the control flow statements.

use kirin_arith::ArithType;

use super::Typed;
use crate::ir::dialects::control::{Control, For, If, While};
use crate::ir::types::SquinType;
use crate::verify::TypeCheck;

delegate!(Control { If, For, While });

/// Check that each arm takes the inputs and yields the types of the results.
impl Typed for If {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.condition, SquinType::Bool);
        for arm in [self.then_body, self.else_body] {
            typing.flows(&self.inputs, &typing.ports(arm));
            typing.flows(&typing.graph_yields(arm), &self.results);
        }
    }
}

/// Check that the graph takes the index and the inputs, and yields the types of its edge ports.
///
/// The bounds and the index have one integer type: `Int`, or `u64` for a
/// loop whose index reads an array.
impl Typed for For {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        let integer = match typing.ty(self.start) {
            SquinType::Number(ArithType::U64) => SquinType::Number(ArithType::U64),
            _ => SquinType::Number(ArithType::I64),
        };
        typing.each([self.start, self.end, self.step], integer);
        if typing
            .integer_constant(self.step)
            .is_some_and(|step| step <= 0)
        {
            typing.fail(self.step, "a positive loop step");
        }
        if !typing.carries(self.body, 1, self.results.len()) {
            return;
        }
        let ports = typing.ports(self.body);
        if !typing.arity(self.inputs.len() + 1, ports.len()) {
            return;
        }
        let (index, rest) = ports.split_first().unwrap();
        typing.exact(*index, integer);
        typing.flows(&self.inputs, rest);
        let carried = &rest[..self.results.len()];
        typing.flows(&typing.graph_yields(self.body), carried);
        typing.flows(carried, &self.results);
    }
}

/// Check that the graph takes the inputs and yields a stop flag and the types of its edge ports.
impl Typed for While {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        if !typing.carries(self.body, 0, self.results.len()) {
            return;
        }
        let ports = typing.ports(self.body);
        typing.flows(&self.inputs, &ports);
        let carried = &ports[..self.results.len()];
        typing.flows(carried, &self.results);
        let yields = typing.graph_yields(self.body);
        if !typing.arity(self.results.len() + 1, yields.len()) {
            return;
        }
        let (stop, rest) = yields.split_first().unwrap();
        typing.expect(*stop, SquinType::Bool);
        typing.flows(rest, carried);
    }
}
