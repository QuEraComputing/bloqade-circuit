//! Check the local rules of a squin program.
//!
//! Every rule reads one graph at a time. The scope rule runs first, because
//! the other rules assume that a graph reads only its own values. A rule
//! asks each statement for its types through the trait `Typed`, which this
//! module owns.
//!
//! The verifier checks linear values by counting their uses in each graph.
//! It also follows the holes that `array.take` leaves in a register within
//! one graph. It does not follow a qubit through a loop.

mod calls;
mod holes;
mod linearity;
mod program;
mod scope;
mod type_check;
mod typing;
mod typing_context;
mod violation;

use kirin::prelude::StageInfo;

use crate::ir::Squin;
pub use calls::calls;
use program::Program;
pub use type_check::TypeCheck;
pub use typing::Typed;
use typing_context::Typing;
pub use violation::{Named, Rule, Site, Violation};

/// Check every kernel of `stage` and return each violation of a rule.
pub fn verify(stage: &StageInfo<Squin>) -> Result<(), Vec<Violation>> {
    let program = Program::new(stage);
    let kernels: Vec<_> = program
        .functions()
        .into_iter()
        .filter_map(|function| Some((function, program.kernel_graph(function)?)))
        .collect();
    let mut scopes = violation::Report::default();
    for &(_, root) in &kernels {
        scope::kernel(program, root, &mut scopes);
        for graph in program.graphs(root) {
            scope::check(program, graph, &mut scopes);
        }
    }
    scopes.finish()?;
    let mut report = violation::Report::default();
    for (function, root) in kernels {
        program
            .definition(function)
            .check(&mut Typing::new(program, &mut report, function));
        let graphs = program.graphs(root);
        for graph in graphs {
            for value in program.graph_definitions(graph) {
                typing_context::validate_type(program, &mut report, value);
            }
            for node in program.nodes(graph) {
                let mut typing = Typing::new(program, &mut report, node);
                program.definition(node).check(&mut typing);
            }
            linearity::check(program, graph, &mut report);
            holes::check(program, graph, &mut report);
        }
    }
    report.finish()
}
