//! Find the `borrow` that lent a wire, through gates, channels and control flow.
//!
//! The walk goes backwards along the wire. A gate or a channel continues the
//! wire of its input. A result of an `if` comes from the yield of each arm,
//! and a result of a loop comes from the yield of its body. A port of a
//! nested graph comes from the input of the statement that owns the graph.

use std::collections::HashSet;

use kirin::prelude::*;

use crate::ir::dialects::control::Control;
use crate::ir::dialects::register::RegisterOp;
use crate::ir::traits::Threads;
use crate::ir::{Squin, query};

/// Tell where a wire comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lender {
    /// The `borrow` statement lent the wire on every path.
    Borrow(Statement),
    /// The wire comes from two different `borrow` statements on two paths.
    Conflict,
    /// The walk cannot tell, for example for a kernel argument or a fresh `alloc`.
    Unknown,
}

/// Return the `borrow` that lent `wire`.
pub fn lender(stage: &StageInfo<Squin>, wire: SSAValue) -> Lender {
    walk(stage, wire, &mut HashSet::new())
}

/// Follow `value` back to the `borrow` that lent it, and skip each value in `seen`.
fn walk(stage: &StageInfo<Squin>, value: SSAValue, seen: &mut HashSet<SSAValue>) -> Lender {
    if !seen.insert(value) {
        return Lender::Unknown;
    }
    match *value.expect_info(stage).kind() {
        SSAKind::Result(statement, index) => result(stage, statement, index, value, seen),
        SSAKind::Port(PortParent::DiGraph(graph), _) => port(stage, graph, value, seen),
        _ => Lender::Unknown,
    }
}

/// Follow the result `index` of `statement`, which is `value`, back to its source.
fn result(
    stage: &StageInfo<Squin>,
    statement: Statement,
    index: usize,
    value: SSAValue,
    seen: &mut HashSet<SSAValue>,
) -> Lender {
    let yielded = |graph: DiGraph, at: usize| query::yields(stage, graph).get(at).copied();
    match statement.definition(stage) {
        Squin::Register(RegisterOp::Borrow(borrow)) if SSAValue::from(borrow.wire) == value => {
            Lender::Borrow(statement)
        }
        Squin::Control(Control::If(arms)) => {
            let [then, other] = [arms.then_body, arms.else_body].map(|arm| {
                yielded(arm, index).map_or(Lender::Unknown, |value| walk(stage, value, seen))
            });
            join(then, other)
        }
        // A `for` yields its carried values, and a `while` yields its stop flag first.
        Squin::Control(Control::For(body)) => follow(stage, yielded(body.body, index), seen),
        Squin::Control(Control::While(body)) => follow(stage, yielded(body.body, index + 1), seen),
        definition => {
            let pairs = definition.threads();
            let input = pairs.iter().find(|(_, out)| SSAValue::from(*out) == value);
            follow(stage, input.map(|(input, _)| *input), seen)
        }
    }
}

/// Follow the port `value` of `graph` back to the input that the owner of `graph` gives it.
fn port(
    stage: &StageInfo<Squin>,
    graph: DiGraph,
    value: SSAValue,
    seen: &mut HashSet<SSAValue>,
) -> Lender {
    let Some(at) = query::ports(stage, graph)
        .iter()
        .position(|port| *port == value)
    else {
        return Lender::Unknown;
    };
    let Some(owner) = graph.expect_info(stage).parent() else {
        return Lender::Unknown;
    };
    let input = match owner.definition(stage) {
        Squin::Control(Control::If(arms)) => arms.inputs.get(at),
        Squin::Control(Control::While(body)) => body.inputs.get(at),
        // Port 0 of a `for` graph is the index, so port `k` takes input `k - 1`.
        Squin::Control(Control::For(body)) => at.checked_sub(1).and_then(|k| body.inputs.get(k)),
        _ => None,
    };
    follow(stage, input.copied(), seen)
}

/// Follow `value` back to its lender, or return `Lender::Unknown` if there is no value.
fn follow(
    stage: &StageInfo<Squin>,
    value: Option<SSAValue>,
    seen: &mut HashSet<SSAValue>,
) -> Lender {
    value.map_or(Lender::Unknown, |value| walk(stage, value, seen))
}

/// Combine the sources of two paths: two different `borrow` statements conflict.
fn join(first: Lender, second: Lender) -> Lender {
    match (first, second) {
        (Lender::Borrow(a), Lender::Borrow(b)) if a == b => Lender::Borrow(a),
        (Lender::Borrow(_), Lender::Borrow(_)) | (Lender::Conflict, _) | (_, Lender::Conflict) => {
            Lender::Conflict
        }
        _ => Lender::Unknown,
    }
}
