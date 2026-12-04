//! Answer the questions that the verifier rules ask about one stage.

use kirin::prelude::*;

use super::violation::Named;
use crate::ir::types::SquinType;
use crate::ir::{Language, query};

/// Answer the questions that the verifier rules ask about one stage.
pub(super) struct Program<'a, L: Language> {
    stage: &'a StageInfo<L>,
}

// A derived `Clone` would require `L: Clone`, and the view only copies a reference.
impl<L: Language> Clone for Program<'_, L> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<L: Language> Copy for Program<'_, L> {}

impl<'a, L: Language> Program<'a, L> {
    pub(super) fn new(stage: &'a StageInfo<L>) -> Self {
        Self { stage }
    }

    pub(super) fn integer_constant(self, value: SSAValue) -> Option<i64> {
        let SSAKind::Result(statement, _) = *value.expect_info(self.stage).kind() else {
            return None;
        };
        self.definition(statement).integer_constant()
    }

    /// Return the type of `value`.
    pub(super) fn ty(self, value: impl Into<SSAValue>) -> SquinType {
        *value.into().expect_info(self.stage).ty()
    }

    /// Return `value` with its text name, such as `%r1`.
    pub(super) fn named(self, value: impl Into<SSAValue>) -> Named {
        let value = value.into();
        let name = query::name(self.stage, value);
        Named { value, name }
    }

    pub(super) fn definition(self, statement: Statement) -> &'a L {
        statement.definition(self.stage)
    }

    pub(super) fn operands(self, statement: Statement) -> impl Iterator<Item = SSAValue> + 'a {
        statement.arguments(self.stage).copied()
    }

    pub(super) fn results(self, statement: Statement) -> impl Iterator<Item = SSAValue> + 'a {
        statement.results(self.stage).map(|result| (*result).into())
    }

    /// Return the definition statement of every function specialization.
    pub(super) fn functions(self) -> Vec<Statement> {
        query::functions(self.stage)
    }

    /// Return the body graph of the kernel `function`.
    pub(super) fn kernel_graph(self, function: Statement) -> Option<DiGraph> {
        query::kernel_graph(self.stage, function)
    }

    /// Return `root` and every graph below it.
    pub(super) fn graphs(self, root: DiGraph) -> Vec<DiGraph> {
        query::nested_graphs(self.stage, root)
    }

    /// Return the nodes of `graph` with each node after the nodes that it reads.
    ///
    /// The scope check reports a cycle first. The other rules then read the
    /// nodes of a cyclic graph in statement order.
    pub(super) fn nodes(self, graph: DiGraph) -> Vec<Statement> {
        let members = || graph.expect_info(self.stage).nodes().collect();
        query::graph_order(self.stage, graph).unwrap_or_else(members)
    }

    /// Tell whether the nodes of `graph` read each other in a cycle.
    pub(super) fn has_cycle(self, graph: DiGraph) -> bool {
        query::graph_order(self.stage, graph).is_none()
    }

    /// Return the ports of `graph`, the edge ports first.
    pub(super) fn ports(self, graph: DiGraph) -> Vec<SSAValue> {
        query::ports(self.stage, graph)
    }

    /// Return the capture ports of `graph`, in order.
    pub(super) fn capture_ports(self, graph: DiGraph) -> Vec<SSAValue> {
        let ports = graph.expect_info(self.stage).capture_ports();
        ports.iter().map(|port| (*port).into()).collect()
    }

    /// Return the ports of `graph` and the results of its nodes.
    pub(super) fn graph_definitions(self, graph: DiGraph) -> Vec<SSAValue> {
        let results = self
            .nodes(graph)
            .into_iter()
            .flat_map(move |node| self.results(node));
        self.ports(graph).into_iter().chain(results).collect()
    }

    /// Return the values that `graph` yields, in order.
    pub(super) fn graph_yields(self, graph: DiGraph) -> Vec<SSAValue> {
        query::yields(self.stage, graph)
    }
}
