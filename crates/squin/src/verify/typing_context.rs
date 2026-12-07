//! Collect type violations while the verifier checks a program.

use kirin::prelude::*;

use super::TypeCheck;
use super::program::Program;
use super::violation::{Report, Violation};
use crate::ir::types::{Element, Length, SquinType};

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

/// Check the bounds that the declared type of `value` must satisfy.
///
/// A register lends at most as many elements as it holds. No value has a
/// tuple type, because a tuple only names the results of a kernel.
pub(crate) fn validate_type(program: Program<'_>, report: &mut Report, value: SSAValue) {
    let mut fail = |expected: String| {
        report.add(Violation::Type {
            value: program.named(value),
            found: program.ty(value),
            expected,
        })
    };
    if let SquinType::Tuple(_) = program.ty(value) {
        fail("a type other than a tuple".into());
    }
    if let SquinType::Tensor(tensor) = program.ty(value) {
        if tensor.element != Element::Wire && tensor.lent != 0 {
            fail("a classical tensor with zero open borrows".into());
        }
        if let Length::Known(length) = tensor.shape.size()
            && u64::from(tensor.lent) > length
        {
            fail(format!("a register with at most {length} open borrows"));
        }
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
