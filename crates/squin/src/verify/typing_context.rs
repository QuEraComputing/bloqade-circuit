//! Collect type violations while the verifier checks a program.

use kirin::prelude::*;

use super::TypeCheck;
use super::program::Program;
use super::violation::{Report, Violation};
use crate::ir::types::SquinType;

/// Give the type rule of one statement the types of the program, and collect its findings.
pub(crate) struct Typing<'a, 'r> {
    program: Program<'a>,
    report: &'r mut Report,
    statement: Statement,
}

impl<'a, 'r> Typing<'a, 'r> {
    /// Start the check of `statement`, which adds each violation to `report`.
    pub(crate) fn new(program: Program<'a>, report: &'r mut Report, statement: Statement) -> Self {
        Self {
            program,
            report,
            statement,
        }
    }
}

/// Check that the declared type of `value` is no tuple, because a tuple only names the results of a kernel.
pub(crate) fn validate_type(program: Program<'_>, report: &mut Report, value: SSAValue) {
    if let SquinType::Tuple(_) = program.ty(value) {
        report.add(Violation::Type {
            value: program.named(value),
            found: program.ty(value),
            expected: "a type other than a tuple".into(),
        });
    }
}

impl TypeCheck for Typing<'_, '_> {
    fn integer_constant(&self, value: SSAValue) -> Option<i64> {
        self.program.integer_constant(value)
    }

    fn ty(&self, value: SSAValue) -> SquinType {
        self.program.ty(value)
    }

    fn ports(&self, graph: DiGraph) -> Vec<SSAValue> {
        self.program.ports(graph)
    }

    fn graph_yields(&self, graph: DiGraph) -> Vec<SSAValue> {
        self.program.graph_yields(graph)
    }

    fn edge_port_count(&self, graph: DiGraph) -> usize {
        self.program.ports(graph).len() - self.program.capture_ports(graph).len()
    }

    fn report_type(&mut self, value: SSAValue, expected: String) {
        let found = self.ty(value);
        let value = self.program.named(value);
        self.report.add(Violation::Type {
            value,
            found,
            expected,
        });
    }

    fn report_arity(&mut self, expected: usize, found: usize) {
        let statement = self.program.site(self.statement);
        self.report.add(Violation::Arity {
            statement,
            expected,
            found,
        });
    }

    fn report_carried(&mut self, carried: usize, results: usize) {
        let statement = self.program.site(self.statement);
        self.report.add(Violation::Carried {
            statement,
            carried,
            results,
        });
    }
}
