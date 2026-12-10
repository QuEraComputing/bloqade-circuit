//! Follow a qubit back to the `array.take` that moved it out of its register.
//!
//! An `array.take` at a run-time index reads the qubit index from the register
//! table. The table stays correct only if the matching `array.set` puts the
//! same qubit back at the same index. This walk checks that rule. It goes
//! backwards along the qubit through gates, channels and nested graphs. A
//! result of an `if` or a loop must come from the port at the same position
//! in each nested graph, so a swap inside a nested graph fails the check.

use kirin::prelude::*;

use crate::ir::dialects::array::ArrayOp;
use crate::ir::dialects::control::Control;
use crate::ir::traits::Threads;
use crate::ir::{Squin, query};

/// Return the index operand of the `array.take` that moved out the qubit of `value`, or `None` if no take did.
pub(super) fn taken_at(stage: &StageInfo<Squin>, value: SSAValue) -> Option<SSAValue> {
    let origin = origin(stage, value)?;
    let SSAKind::Result(statement, _) = *origin.expect_info(stage).kind() else {
        return None;
    };
    match statement.definition(stage) {
        Squin::Array(ArrayOp::Take(take)) => Some(take.index),
        _ => None,
    }
}

/// Return the value that starts the qubit of `value`: an `array.take` result, a port of the graph of `value`, or `None`.
fn origin(stage: &StageInfo<Squin>, value: SSAValue) -> Option<SSAValue> {
    let SSAKind::Result(statement, index) = *value.expect_info(stage).kind() else {
        return matches!(value.expect_info(stage).kind(), SSAKind::Port(..)).then_some(value);
    };
    let input = match statement.definition(stage) {
        Squin::Array(ArrayOp::Take(take)) if SSAValue::from(take.result) == value => {
            return Some(value);
        }
        Squin::Control(Control::If(arms)) => {
            let [then, other] =
                [arms.then_body, arms.else_body].map(|arm| through(stage, arm, index));
            then.filter(|at| Some(*at) == other)
                .and_then(|at| arms.inputs.get(at))
        }
        Squin::Control(Control::For(body)) => through(stage, body.body, index)
            .filter(|at| *at == index + 1)
            .and_then(|_| body.inputs.get(index)),
        Squin::Control(Control::While(body)) => through(stage, body.body, index + 1)
            .filter(|at| *at == index)
            .and_then(|_| body.inputs.get(index)),
        definition => {
            let pairs = definition.threads();
            let pair = pairs.iter().find(|(_, out)| SSAValue::from(*out) == value);
            return pair.and_then(|(input, _)| origin(stage, *input));
        }
    };
    input.and_then(|input| origin(stage, *input))
}

/// Return the position of the port of `graph` that the yield at position `at` continues.
fn through(stage: &StageInfo<Squin>, graph: DiGraph, at: usize) -> Option<usize> {
    let value = *query::yields(stage, graph).get(at)?;
    let port = origin(stage, value)?;
    query::ports(stage, graph).iter().position(|p| *p == port)
}
