//! Draw the boxes of nested graphs, with their ports and yields, and the kernel graph.

use kirin::prelude::*;

use super::engine::DotEmitter;
use super::source::{Anchor, Kind, Source, quote, short};
use super::{DotError, View};
use crate::ir::{Language, query};

/// Fill the box of a control flow statement.
pub(super) const OUTER: &str = "#f7f9fc";
/// Fill the box of one arm of an `if`, which sits inside the box of the `if`.
pub(super) const INNER: &str = "#ffffff";

impl<L: Language> DotEmitter<'_, L> {
    /// Draw a box with the fill `fill` around the lines that `body` writes, and return the box name and the value of `body`.
    ///
    /// `body` receives the box name and returns the label of the box, because
    /// the label of a `while` names the stop flag that the body computes.
    pub(super) fn boxed<R>(
        &mut self,
        fill: &str,
        body: impl FnOnce(&mut Self, &str) -> Result<(String, R), DotError>,
    ) -> Result<(String, R), DotError> {
        let cluster = self.fresh("cluster_");
        self.line(format!("subgraph {cluster} {{"));
        let value = self.deeper(|emitter| {
            emitter.line(format!("style=\"rounded,filled\"; fillcolor=\"{fill}\";"));
            let (label, value) = body(emitter, &cluster)?;
            emitter.line(format!("label={};", quote(&label)));
            Ok::<_, DotError>(value)
        })?;
        self.line("}".to_string());
        Ok((cluster, value))
    }

    /// Draw an invisible point that an edge can start or end at, and return its name.
    ///
    /// Graphviz drops a box without nodes, so an empty arm of an `if` keeps
    /// its box through this point.
    pub(super) fn point(&mut self) -> String {
        let id = self.fresh("a");
        self.line(format!(
            "{id} [shape=point, width=0.02, height=0.02, style=invis];"
        ));
        id
    }

    /// Give each port of `graph` its drawing, and return the names of the port nodes.
    ///
    /// The full view draws each port as an oval on one row, with an edge from
    /// the value in `inputs` at the same position. A capture has a dashed
    /// border. The simple view draws no port, and each port stands for its
    /// input, so an edge runs from the outer node to the inner node that
    /// reads the port. A port without an input, such as a kernel parameter,
    /// stands for its short name.
    ///
    /// If `carried` holds, the graph is a loop body. A classical edge port of
    /// a loop then changes from run to run, so it stands for its short name
    /// and keeps the edges of its input.
    pub(super) fn enter(
        &mut self,
        graph: DiGraph,
        inputs: &[SSAValue],
        carried: bool,
    ) -> Vec<String> {
        let ports = query::ports(self.program, graph);
        let captures: Vec<SSAValue> = graph
            .expect_info(self.program)
            .capture_ports()
            .iter()
            .map(|port| (*port).into())
            .collect();
        let mut names = Vec::new();
        for (position, port) in ports.iter().enumerate() {
            let input = inputs.get(position).copied();
            let source = match (self.view, input) {
                (View::Simple, Some(input)) => {
                    let mut source = self.source(input);
                    let classical = Kind::of(self.ty(*port)) == Kind::Classical;
                    if carried && classical && !captures.contains(port) {
                        source.text = short(&query::name(self.program, *port));
                    }
                    source
                }
                (View::Simple, None) => {
                    Source::new(short(&query::name(self.program, *port)), Vec::new())
                }
                (View::Full, _) => {
                    let id = self.fresh("p");
                    let name = query::name(self.program, *port);
                    let (prefix, style) = match captures.contains(port) {
                        true => ("capture ", "dashed,filled"),
                        false => ("", "filled"),
                    };
                    let label = quote(&format!("{prefix}{name}: {}", self.ty(*port)));
                    self.line(format!("{id} [label={label}, shape=ellipse, style=\"{style}\", fillcolor=\"#eef3f8\"];"));
                    if let Some(input) = input {
                        self.connect(input, &id, None);
                    }
                    names.push(id.clone());
                    Source::new(name, vec![Anchor::node(id)])
                }
            };
            self.sources.insert(*port, source);
        }
        if names.len() > 1 {
            self.line(format!("{{ rank=same; {}; }}", names.join("; ")));
        }
        names
    }

    /// Draw the yields of `graph` as one node with the label `label` in the full view, and return its name.
    ///
    /// The simple view draws no yield node and returns `None`.
    pub(super) fn leave(&mut self, graph: DiGraph, label: &str) -> Option<String> {
        if self.view == View::Simple {
            return None;
        }
        let id = self.fresh("y");
        self.line(format!(
            "{id} [label={}, shape=plain, fontcolor=\"#555555\"];",
            quote(label)
        ));
        for value in query::yields(self.program, graph) {
            self.connect(value, &id, None);
        }
        Some(id)
    }

    /// Draw a dotted edge from the yield node `from` back to each port node in `ports`, as the next run of a loop.
    ///
    /// `values` holds the port at each position of `ports`, and the edge
    /// takes the color of its kind.
    pub(super) fn back(&mut self, from: &str, ports: &[String], values: &[SSAValue]) {
        for (port, value) in ports.iter().zip(values) {
            let style = Kind::of(self.ty(*value)).style();
            self.edge(format!(
                "{from} -> {port} [{style}, style=dotted, constraint=false];"
            ));
        }
    }

    /// Let each of `results` start at `anchor`, with the text at its position in `texts`.
    pub(super) fn leave_box(&mut self, results: &[SSAValue], anchor: Anchor, texts: Vec<String>) {
        for (position, result) in results.iter().enumerate() {
            let text = match self.view {
                View::Full => query::name(self.program, *result),
                View::Simple => texts.get(position).cloned().unwrap_or_default(),
            };
            let from = vec![anchor.clone()];
            self.sources.insert(*result, Source::new(text, from));
        }
    }

    /// Draw the kernel graph `body`: its parameters, its nodes and its return value.
    pub(super) fn kernel(&mut self, body: DiGraph) -> Result<(), DotError> {
        self.enter(body, &[], false);
        self.graph(body)?;
        let returned = query::yields(self.program, body);
        let label = match self.view {
            View::Full => "return".to_string(),
            View::Simple => {
                let texts: Vec<String> = returned.iter().map(|value| self.text(*value)).collect();
                format!("return {}", texts.join(", "))
            }
        };
        let id = self.fresh("y");
        self.line(format!(
            "{id} [label={}, shape=plain, fontcolor=\"#555555\"];",
            quote(&label)
        ));
        for value in returned {
            self.connect(value, &id, None);
        }
        Ok(())
    }
}
