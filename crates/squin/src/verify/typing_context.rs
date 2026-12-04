//! Collect type violations while the verifier checks a program.

use kirin::prelude::*;

use super::TypeCheck;
use super::program::Program;
use super::violation::{Report, Violation};
use crate::ir::Language;
use crate::ir::types::{Element, Length, SquinType};

/// Give the type rules of the statements the types of the program, and collect their findings.
pub(crate) struct Typing<'a, 'r, L: Language> {
    program: Program<'a, L>,
    report: &'r mut Report,
}

impl<'a, 'r, L: Language> Typing<'a, 'r, L> {
    pub(crate) fn new(program: Program<'a, L>, report: &'r mut Report) -> Self {
        Self { program, report }
    }

    /// Check the bounds that a declared type must satisfy.
    ///
    /// A register lends at most as many elements as it holds. No value has a
    /// tuple type, because a tuple only names the results of a kernel.
    pub(crate) fn validate_type(&mut self, value: SSAValue) {
        if let SquinType::Tuple(_) = self.ty(value) {
            self.fail(value, "a type other than a tuple");
        }
        if let SquinType::Tensor(tensor) = self.ty(value) {
            if tensor.element != Element::Wire && tensor.lent != 0 {
                self.fail(value, "a classical tensor with zero open borrows");
            }
            if let Length::Known(length) = tensor.shape.size()
                && u64::from(tensor.lent) > length
            {
                self.fail(
                    value,
                    format!("a register with at most {length} open borrows"),
                );
            }
        }
    }
}

impl<L: Language> TypeCheck for Typing<'_, '_, L> {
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
        self.report.add(Violation::Arity { expected, found });
    }

    fn report_carried(&mut self, carried: usize, results: usize) {
        self.report.add(Violation::Carried { carried, results });
    }
}
