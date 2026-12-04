//! Check that each graph uses each of its wires, registers and slots exactly once.

use std::collections::HashMap;

use kirin::prelude::*;

use super::program::Program;
use super::violation::{Report, Violation};
use crate::ir::Language;

/// Check the linear values of `graph`.
///
/// A node operand and a yield each use a value once. The scope check proves
/// that a graph reads no outer value, so every use of a value of `graph`
/// sits in `graph`. A linear value enters a nested graph as an operand of
/// the statement that owns it, which counts as one use. A capture holds a
/// value that every run of a loop reads again, so no capture is linear.
pub(super) fn check<L: Language>(program: Program<'_, L>, graph: DiGraph, report: &mut Report) {
    for value in program.capture_ports(graph) {
        let ty = program.ty(value);
        if ty.is_linear() {
            let value = program.named(value);
            report.add(Violation::LinearCapture { value, ty });
        }
    }
    let mut uses: HashMap<SSAValue, usize> = HashMap::new();
    let reads = program
        .nodes(graph)
        .into_iter()
        .flat_map(|node| program.operands(node));
    for value in reads.chain(program.graph_yields(graph)) {
        *uses.entry(value).or_default() += 1;
    }
    for value in program.graph_definitions(graph) {
        let ty = program.ty(value);
        let count = uses.get(&value).copied().unwrap_or(0);
        if ty.is_linear() && count != 1 {
            let value = program.named(value);
            report.add(Violation::Uses {
                value,
                ty,
                uses: count,
            });
        }
    }
}
