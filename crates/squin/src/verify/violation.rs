//! Name the verifier rules and describe each violation that the verifier reports.

use std::fmt;

use kirin::prelude::{DiGraph, SSAValue, Statement};

use crate::ir::types::SquinType;

/// Name the verifier rule that a program breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rule {
    /// A graph reads a value of another graph, or its nodes read each other in a cycle.
    Scope,
    /// A statement has an operand or a result of the wrong type.
    Type,
    /// A qubit or a register has a number of uses other than one.
    SingleUse,
    /// A capture holds a linear value, or a kernel graph has a capture.
    Capture,
    /// A named call requires one live kernel specialization. A kernel cannot call itself.
    Call,
    /// An `array.take` reads a hole, an `array.set` fills a full element, or a statement reads a register with a hole.
    Hole,
}

/// Hold an SSA value with its name in the program text, such as `%r1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// Hold the value.
    pub value: SSAValue,
    /// Hold the name of the value in the program text.
    pub name: String,
}

impl fmt::Display for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Hold a statement with its description in the program text, such as `the statement that defines %r1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    /// Hold the statement.
    pub statement: Statement,
    /// Hold the description of the statement.
    pub name: String,
}

impl fmt::Display for Site {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Describe one place where a program breaks a verifier rule.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Violation {
    #[error(
        "A graph reads {value} from another graph. Pass it as an input of the statement that owns the graph."
    )]
    OuterRead { value: Named },
    #[error("The graph {graph} has a cycle, so its nodes have no order to run in.")]
    GraphCycle { graph: DiGraph },
    #[error("{value} has the type {found}, and its statement needs {expected}.")]
    Type {
        value: Named,
        found: SquinType,
        expected: String,
    },
    #[error("At {statement}, {found} values arrive where {expected} must arrive.")]
    Arity {
        statement: Site,
        expected: usize,
        found: usize,
    },
    #[error(
        "At {statement}, the loop has {results} results, and its graph carries {carried} edge ports. Give the loop one result for each carried edge port."
    )]
    Carried {
        statement: Site,
        carried: usize,
        results: usize,
    },
    #[error("{value} has the linear type {ty} and {uses} uses.")]
    Uses {
        value: Named,
        ty: SquinType,
        uses: usize,
    },
    #[error("The capture {value} has the linear type {ty}. Pass it as an edge port of the graph.")]
    LinearCapture { value: Named, ty: SquinType },
    #[error("A call runs {callee}, which is no kernel of the stage.")]
    UnknownCallee { callee: String },
    #[error(transparent)]
    AmbiguousCallee(#[from] crate::ir::query::AmbiguousCallee),
    #[error("The kernel {function} reaches itself through its calls. A kernel cannot call itself.")]
    Recursion { function: String },
    #[error("The kernel graph has the capture {value}. A kernel receives its arguments as ports.")]
    KernelCapture { value: Named },
    #[error("At {at}, {problem}.")]
    Hole { at: String, problem: String },
}

impl Violation {
    /// Return the rule that the program breaks.
    pub fn rule(&self) -> Rule {
        match self {
            Violation::OuterRead { .. } | Violation::GraphCycle { .. } => Rule::Scope,
            Violation::Type { .. } | Violation::Arity { .. } | Violation::Carried { .. } => {
                Rule::Type
            }
            Violation::Uses { .. } => Rule::SingleUse,
            Violation::LinearCapture { .. } | Violation::KernelCapture { .. } => Rule::Capture,
            Violation::UnknownCallee { .. }
            | Violation::AmbiguousCallee(_)
            | Violation::Recursion { .. } => Rule::Call,
            Violation::Hole { .. } => Rule::Hole,
        }
    }
}

/// Collect the violations that the rules find.
#[derive(Default)]
pub(super) struct Report {
    violations: Vec<Violation>,
}

impl Report {
    /// Add `violation` to the report.
    pub(super) fn add(&mut self, violation: Violation) {
        self.violations.push(violation);
    }

    /// Return every violation of the report, or `Ok` if it has none.
    pub(super) fn finish(self) -> Result<(), Vec<Violation>> {
        if self.violations.is_empty() {
            Ok(())
        } else {
            Err(self.violations)
        }
    }
}
