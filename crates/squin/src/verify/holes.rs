//! Check that each register gets back a qubit for each hole before a
//! statement reads the whole register.
//!
//! `array.take` moves one qubit out of a register and leaves a hole at its
//! index. `array.set` fills a hole. The rule follows the holes of each
//! register value from the statement that defines it. A port, an allocation
//! and every other statement give a register with no hole.
//!
//! The rule names a hole by its constant index, or by the SSA value of a run-
//! time index. Two different run-time values can name the same index. So the
//! rule keeps every hole exact with two limits:
//!
//! - A take at a run-time index needs a register with no hole, and a register
//!   with a run-time hole allows no other take.
//! - A set must name a hole by the same constant, or by the same SSA value
//!   that the take used.
//!
//! Every other statement reads the whole register, so the rule rejects a
//! register with a hole as its operand. This covers `if`, `for`, `while` and
//! `call` too: a program fills every hole before a register enters a nested
//! graph or another kernel.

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

impl Key {
    /// Return true if only the run time knows the index.
    fn runtime(&self) -> bool {
        matches!(self, Key::Value(_))
    }
}

/// Check the takes, the sets and the register reads of `graph`.
pub(super) fn check(program: Program<'_>, graph: DiGraph, report: &mut Report) {
    let mut holes: HashMap<SSAValue, Vec<Key>> = HashMap::new();
    let of = |holes: &HashMap<SSAValue, Vec<Key>>, value: SSAValue| {
        holes.get(&value).cloned().unwrap_or_default()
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
                let (index, mut list) = (key(take.index), of(&holes, take.vector));
                let array = program.named(take.vector);
                if list.contains(&index) {
                    problem(format!(
                        "{array} has a hole at index {}, so no qubit is there to take",
                        text(index)
                    ));
                } else if !list.is_empty() && (index.runtime() || list.iter().any(Key::runtime)) {
                    problem(format!(
                        "{array} has holes at {}. A take at a run-time index needs a register with no other hole",
                        names(&list, &text)
                    ));
                } else {
                    list.push(index);
                }
                holes.insert(take.array_out.into(), list);
            }
            Squin::Array(ArrayOp::Set(set)) if set.typ.element.ty().is_linear() => {
                let (index, mut list) = (key(set.index), of(&holes, set.vector));
                match list.iter().position(|hole| *hole == index) {
                    Some(at) => {
                        list.remove(at);
                    }
                    None => {
                        let array = program.named(set.vector);
                        problem(format!(
                            "{array} has no hole at index {}. Set a qubit at the index that array.take used",
                            text(index)
                        ));
                    }
                }
                holes.insert(set.result.into(), list);
            }
            _ => {
                for operand in program.operands(node) {
                    let list = of(&holes, operand);
                    if !list.is_empty() {
                        let value = program.named(operand);
                        problem(format!(
                            "{value} has holes at {}. Set a qubit into each hole first",
                            names(&list, &text)
                        ));
                    }
                }
            }
        }
    }
    for value in program.graph_yields(graph) {
        let list = of(&holes, value);
        if !list.is_empty() {
            let value = program.named(value);
            report.add(Violation::Hole {
                at: format!("the yield of the graph {graph}"),
                problem: format!("{value} has holes at {}", names(&list, &text)),
            });
        }
    }
}

/// Write the indices of `list` as one comma-separated text.
fn names(list: &[Key], text: &impl Fn(Key) -> String) -> String {
    let indices: Vec<String> = list.iter().copied().map(text).collect();
    indices.join(", ")
}
