//! Hold the state of the Graphviz emitter and walk the graphs of a kernel.

use std::collections::{HashMap, HashSet};
use std::convert::Infallible;

use kirin::prelude::*;
use kirin_interpreter::dialect::{Interp, Interpretable};
use kirin_interpreter::{EnvIndex, EnvStore};

use super::source::{Source, quote};
use super::{DotError, EmitDot, View};
use crate::ir::types::SquinType;
use crate::ir::{Squin, query};

/// Run the `EmitDot` rules over one kernel and collect the lines of the picture.
///
/// The engine keeps the drawing of each SSA value in `sources`. It writes the
/// nodes and boxes in `lines` while it walks, and the edges in `edges`, which
/// come after all nodes in the output.
pub struct DotEmitter<'a> {
    pub(super) program: &'a StageInfo<Squin>,
    pub(super) view: View,
    stage: CompileStage,
    index: EnvIndex,
    current: Option<Statement>,
    pub(super) sources: HashMap<SSAValue, Source>,
    lines: Vec<String>,
    depth: usize,
    edges: Vec<String>,
    seen: HashSet<String>,
    next: usize,
}

impl<'a> DotEmitter<'a> {
    /// Start an emitter for the stage `stage` of `program` that draws in the view `view`.
    pub(super) fn new(program: &'a StageInfo<Squin>, stage: CompileStage, view: View) -> Self {
        let index = EnvStore::<Infallible, SSAValue, ()>::new().alloc();
        Self {
            program,
            view,
            stage,
            index,
            current: None,
            sources: HashMap::new(),
            lines: Vec::new(),
            depth: 1,
            edges: Vec::new(),
            seen: HashSet::new(),
            next: 0,
        }
    }

    /// Run the rule of each node of `graph` in dependency order.
    ///
    /// A graph with a cycle has no such order, so the walk then keeps the
    /// statement order. The picture still shows the cycle.
    pub(super) fn graph(&mut self, graph: DiGraph) -> Result<(), DotError> {
        let members = || graph.expect_info(self.program).nodes().collect();
        let order = query::graph_order(self.program, graph).unwrap_or_else(members);
        for node in order {
            let outer = self.current.replace(node);
            let result = node.definition(self.program).interpret(self);
            self.current = outer;
            result?;
        }
        Ok(())
    }

    /// Return the statement whose rule runs now.
    pub(super) fn current(&self) -> Statement {
        self.current
            .expect("the emitter sets the statement before it runs a rule")
    }

    /// Return the operands of the statement whose rule runs now.
    pub(super) fn operands(&self) -> Vec<SSAValue> {
        self.current().arguments(self.program).copied().collect()
    }

    /// Return the results of the statement whose rule runs now.
    pub(super) fn results(&self) -> Vec<SSAValue> {
        let results = self.current().results(self.program);
        results.map(|result| (*result).into()).collect()
    }

    /// Return the type of `value`.
    pub(super) fn ty(&self, value: SSAValue) -> SquinType {
        *value.expect_info(self.program).ty()
    }

    /// Return a new Graphviz name with the prefix `prefix`, such as `n4`.
    pub(super) fn fresh(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}{}", self.next)
    }

    /// Write `line` at the depth of the box that the walk is in.
    pub(super) fn line(&mut self, line: String) {
        self.lines
            .push(format!("{}{line}", "  ".repeat(self.depth)));
    }

    /// Run `body` one box deeper, so its lines get one more indent.
    pub(super) fn deeper<R>(&mut self, body: impl FnOnce(&mut Self) -> R) -> R {
        self.depth += 1;
        let result = body(self);
        self.depth -= 1;
        result
    }

    /// Add the edge `line` unless the picture already has the same edge.
    pub(super) fn edge(&mut self, line: String) {
        if self.seen.insert(line.clone()) {
            self.edges.push(format!("  {line}"));
        }
    }

    /// Return the whole `digraph` text with the title `title`.
    pub(super) fn finish(self, title: &str) -> String {
        let mut text = String::from("digraph squin {\n");
        for line in HEADER {
            text.push_str(&format!("  {line}\n"));
        }
        text.push_str(&format!("  label={};\n", quote(title)));
        for line in self.lines.iter().chain(&self.edges) {
            text.push_str(line);
            text.push('\n');
        }
        text.push_str("}\n");
        text
    }
}

/// Set the fonts, the spacing and the look of the boxes, nodes and edges.
///
/// `compound=true` lets an edge end at the border of a box, and
/// `newrank=true` lets the ports of a box share one row.
const HEADER: [&str; 4] = [
    "graph [fontname=\"Menlo\", fontsize=11, compound=true, newrank=true, nodesep=0.3, ranksep=0.35, labeljust=l, labelloc=t, style=rounded, color=\"#aaaaaa\"];",
    "node [fontname=\"Menlo\", fontsize=10, shape=box, style=\"rounded,filled\", fillcolor=\"#ffffff\", color=\"#666666\", height=0.28];",
    "edge [fontname=\"Menlo\", fontsize=8, color=\"#999999\", arrowsize=0.5];",
    "",
];

impl Interp for DotEmitter<'_> {
    type Value = ();
    type Error = DotError;
    type Effect = ();
    type Semantics = EmitDot;

    fn stage(&self) -> CompileStage {
        self.stage
    }

    fn statement(&self) -> Statement {
        self.current()
    }

    fn index(&self) -> EnvIndex {
        self.index
    }
}
