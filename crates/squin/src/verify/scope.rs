//! Check that every graph reads only its own values and runs in some order.

use std::collections::HashSet;

use kirin::prelude::*;

use super::program::Program;
use super::violation::{Report, Violation};
use crate::ir::Language;

/// Check `graph`: it has no cycle, and its nodes and yields read only values of the graph.
///
/// A node can read a port, a capture, or the result of any node of the
/// graph. The node order of a graph carries no meaning, so a node can read a
/// node that the text lists after it. Kirin's parser lets a graph name an
/// outer value, and this check rejects that read: every outer value enters
/// through an operand of the statement that owns the graph.
pub(super) fn check<L: Language>(program: Program<'_, L>, graph: DiGraph, report: &mut Report) {
    if program.has_cycle(graph) {
        report.add(Violation::GraphCycle { graph });
    }
    let local: HashSet<SSAValue> = program.graph_definitions(graph).into_iter().collect();
    let reads = program
        .nodes(graph)
        .into_iter()
        .flat_map(|node| program.operands(node));
    for operand in reads.chain(program.graph_yields(graph)) {
        if !local.contains(&operand) {
            let value = program.named(operand);
            report.add(Violation::OuterRead { value });
        }
    }
}

/// Check that the kernel graph `graph` has no captures.
///
/// A call binds its arguments to every port of the kernel graph in order, so
/// a capture would receive an argument that the signature does not name.
pub(super) fn kernel<L: Language>(program: Program<'_, L>, graph: DiGraph, report: &mut Report) {
    for capture in program.capture_ports(graph) {
        let value = program.named(capture);
        report.add(Violation::KernelCapture { value });
    }
}
