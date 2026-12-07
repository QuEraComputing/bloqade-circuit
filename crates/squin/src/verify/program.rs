//! Answer the questions that the verifier rules ask about one stage.

use kirin::prelude::*;

use super::violation::{Named, Site};
use crate::ir::types::SquinType;
use crate::ir::{Squin, query};

/// Answer the questions that the verifier rules ask about one stage.
#[derive(Clone, Copy)]
pub(super) struct Program<'a> {
    stage: &'a StageInfo<Squin>,
}

impl<'a> Program<'a> {
    /// Return a view of `stage`.
    pub(super) fn new(stage: &'a StageInfo<Squin>) -> Self {
        Self { stage }
    }

    /// Return the value of the integer constant that defines `value`, if a constant defines it.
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

    /// Return `statement` with a description that names it in the program text.
    ///
    /// The description names the kernel graph of a kernel, else the first
    /// result, else the first owned graph, else the first operand.
    pub(super) fn site(self, statement: Statement) -> Site {
        let graph = |graph: DiGraph| match query::graph_name(self.stage, graph) {
            Some(name) => format!("^{name}"),
            None => graph.to_string(),
        };
        let definition = self.definition(statement);
        let name = if let Some(kernel) = definition.kernel() {
            format!("the kernel {}", graph(kernel.body))
        } else if let Some(result) = self.results(statement).next() {
            format!("the statement that defines {}", self.named(result))
        } else if let Some(owned) = definition.digraphs().next() {
            format!("the statement that owns {}", graph(*owned))
        } else if let Some(operand) = self.operands(statement).next() {
            format!("the statement that reads {}", self.named(operand))
        } else {
            "a statement without operands or results".to_string()
        };
        Site { statement, name }
    }

    /// Return the definition of `statement`.
    pub(super) fn definition(self, statement: Statement) -> &'a Squin {
        statement.definition(self.stage)
    }

    /// Return the operands of `statement`, in order.
    pub(super) fn operands(self, statement: Statement) -> impl Iterator<Item = SSAValue> + 'a {
        statement.arguments(self.stage).copied()
    }

    /// Return the results of `statement`, in order.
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
