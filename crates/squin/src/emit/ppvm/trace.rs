//! Follow a wire back to the port of its graph that it continues.
//!
//! A run-time `tensor.update` reads the qubit index of its cell from the
//! register table. The table stays correct only if the body yields the qubit
//! of the cell port back to the cell. This walk checks that rule. It goes
//! backwards along the wire through gates, channels and nested graphs. A
//! result of an `if`, a loop or an update must come from the port at the
//! same position in each nested graph, so a swap inside a nested graph fails
//! the check.

use kirin::prelude::*;

use crate::ir::dialects::control::Control;
use crate::ir::dialects::tensor::TensorOp;
use crate::ir::traits::Threads;
use crate::ir::{Squin, query};

/// Return the port of the graph of `value` that `value` continues, or `None` if it continues no port.
pub(super) fn port_of(stage: &StageInfo<Squin>, value: SSAValue) -> Option<SSAValue> {
    let SSAKind::Result(statement, index) = *value.expect_info(stage).kind() else {
        return matches!(value.expect_info(stage).kind(), SSAKind::Port(..)).then_some(value);
    };
    let input = match statement.definition(stage) {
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
        Squin::Tensor(TensorOp::Update(update)) if index >= update.results.len() => {
            let extra = index - update.results.len();
            let at = update.cell_count() + extra;
            through(stage, update.body, at)
                .filter(|found| *found == at)
                .and_then(|_| update.inputs.get(extra))
        }
        definition => {
            let pairs = definition.threads();
            let pair = pairs.iter().find(|(_, out)| SSAValue::from(*out) == value);
            return pair.and_then(|(input, _)| port_of(stage, *input));
        }
    };
    input.and_then(|input| port_of(stage, *input))
}

/// Return the position of the port of `graph` that the yield at position `at` continues.
fn through(stage: &StageInfo<Squin>, graph: DiGraph, at: usize) -> Option<usize> {
    let value = *query::yields(stage, graph).get(at)?;
    let port = port_of(stage, value)?;
    query::ports(stage, graph).iter().position(|p| *p == port)
}
