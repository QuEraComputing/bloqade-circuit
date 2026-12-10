//! Check that each register gets back a qubit for each hole before a statement reads the whole register.
//!
//! `array.take` moves one qubit out of a register and leaves a hole at its
//! index. `array.set` fills a hole. The rule follows the holes of each
//! register value from the statement that defines it. A port, an allocation
//! and every other statement give a register with no hole.
//!
//! The rule names a hole by its constant index, or by the SSA value of a
//! run-time index. Two different run-time values can name the same index, so
//! a set at an index that the rule cannot match makes the holes unknown. The
//! rule then checks nothing more on that register.

use std::collections::HashMap;

use kirin::prelude::*;

use super::program::Program;
use super::violation::{Report, Violation};
use crate::ir::Squin;
use crate::ir::dialects::array::ArrayOp;

/// Name the index of one hole.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    /// A constant index.
    Constant(i64),
    /// An index that only the run time knows.
    Value(SSAValue),
}

/// Hold the holes of a register, or `None` if the rule cannot tell them.
type Holes = Option<Vec<Key>>;

/// Check the takes, the sets and the register reads of `graph`.
pub(super) fn check(program: Program<'_>, graph: DiGraph, report: &mut Report) {
    let mut holes: HashMap<SSAValue, Holes> = HashMap::new();
    let of = |holes: &HashMap<SSAValue, Holes>, value: SSAValue| {
        holes.get(&value).cloned().unwrap_or(Some(Vec::new()))
    };
    let key = |index: SSAValue| match program.integer_constant(index) {
        Some(constant) => Key::Constant(constant),
        None => Key::Value(index),
    };
    let text = |key: Key| match key {
        Key::Constant(constant) => constant.to_string(),
        Key::Value(value) => program.named(value).to_string(),
    };
    for node in program.nodes(graph) {
        let mut problem = |what: String| {
            let at = program.site(node).name;
            report.add(Violation::Hole { at, problem: what });
        };
        match program.definition(node) {
            Squin::Array(ArrayOp::Take(take)) => {
                let (index, mut found) = (key(take.index), of(&holes, take.vector));
                if let Some(list) = &mut found {
                    if list.contains(&index) {
                        let array = program.named(take.vector);
                        problem(format!("{array} has a hole at index {}, so no qubit is there to take", text(index)));
                    } else {
                        list.push(index);
                    }
                }
                holes.insert(take.result.into(), Some(Vec::new()));
                holes.insert(take.array_out.into(), found);
            }
            Squin::Array(ArrayOp::Set(set)) if set.typ.element.ty().is_linear() => {
                let (index, mut found) = (key(set.index), of(&holes, set.vector));
                if let Some(list) = &found {
                    let runtime = |key: &Key| matches!(key, Key::Value(_));
                    if let Some(at) = list.iter().position(|hole| *hole == index) {
                        found.as_mut().unwrap().remove(at);
                    } else if runtime(&index) || list.iter().any(runtime) {
                        found = None;
                    } else {
                        let array = program.named(set.vector);
                        problem(format!("{array} holds a qubit at index {}. Take it out first", text(index)));
                    }
                }
                holes.insert(set.result.into(), found);
            }
            _ => {
                for operand in program.operands(node) {
                    full(program, operand, &of(&holes, operand), &text, &mut problem);
                }
            }
        }
    }
    for value in program.graph_yields(graph) {
        let found = of(&holes, value);
        if let Some(list) = found.filter(|list| !list.is_empty()) {
            let indices: Vec<String> = list.into_iter().map(text).collect();
            let value = program.named(value);
            report.add(Violation::Hole {
                at: format!("the yield of the graph {graph}"),
                problem: format!("{value} has holes at {}", indices.join(", ")),
            });
        }
    }
}

/// Report `operand` if it is a register with a known hole.
fn full(
    program: Program<'_>,
    operand: SSAValue,
    holes: &Holes,
    text: &impl Fn(Key) -> String,
    problem: &mut impl FnMut(String),
) {
    let Some(list) = holes else { return };
    if list.is_empty() || !program.ty(operand).is_register() {
        return;
    }
    let indices: Vec<String> = list.iter().copied().map(text).collect();
    let value = program.named(operand);
    problem(format!(
        "{value} has holes at {}. Set a qubit into each hole first",
        indices.join(", ")
    ));
}
