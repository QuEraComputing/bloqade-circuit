//! Draw one statement as a node, or fold it into the labels of the statements that read it.

use kirin::prelude::*;

use super::View;
use super::engine::DotEmitter;
use super::source::{Anchor, Kind, Source, quote, short};
use crate::ir::types::SquinType;
use crate::ir::{Language, query};

impl<L: Language> DotEmitter<'_, L> {
    pub(super) fn operands(&self) -> Vec<SSAValue> {
        self.current().arguments(self.program).copied().collect()
    }

    pub(super) fn results(&self) -> Vec<SSAValue> {
        let results = self.current().results(self.program);
        results.map(|result| (*result).into()).collect()
    }

    pub(super) fn ty(&self, value: SSAValue) -> SquinType {
        *value.expect_info(self.program).ty()
    }

    /// Return the drawing of `value`, or a source with its short name if the walk has not drawn it.
    pub(super) fn source(&self, value: SSAValue) -> Source {
        self.sources
            .get(&value)
            .cloned()
            .unwrap_or_else(|| Source::new(short(&query::name(self.program, value)), Vec::new()))
    }

    pub(super) fn text(&self, value: SSAValue) -> String {
        self.source(value).text
    }

    /// Draw the statement as a node with the label `name` and an edge from each operand.
    ///
    /// The simple view adds the text of each value in `params` in brackets,
    /// as in `rz(0.25)`, and the text of each wire that has one, as in `h r[i]`.
    pub(super) fn node(&mut self, name: &str, params: &[SSAValue]) {
        let operands = self.operands();
        let mut label = name.to_string();
        if self.view == View::Simple {
            if !params.is_empty() {
                let texts: Vec<String> = params.iter().map(|value| self.text(*value)).collect();
                label = format!("{label}({})", texts.join(", "));
            }
            let wires = operands
                .iter()
                .filter(|value| self.ty(**value) == SquinType::Wire);
            let named: Vec<String> = wires
                .map(|value| self.text(*value))
                .filter(|text| !text.is_empty())
                .collect();
            if !named.is_empty() {
                label = format!("{label} {}", named.join(", "));
            }
        }
        let id = self.fresh("n");
        self.line(format!("{id} [label={}];", quote(&label)));
        for operand in &operands {
            self.connect(*operand, &id, None);
        }
        let texts = self.inherited(&operands);
        for (result, text) in self.results().into_iter().zip(texts) {
            let from = vec![Anchor::node(id.clone())];
            let text = match self.view {
                View::Full => query::name(self.program, result),
                View::Simple => text,
            };
            self.sources.insert(result, Source::new(text, from));
        }
    }

    /// Draw a node `name` in the full view, and fold the statement into the text `expression` in the simple view.
    ///
    /// `expression` receives the texts of the operands in order. The folded
    /// result keeps the nodes of its operands, so an edge still joins a
    /// measurement to the box whose condition reads its result.
    pub(super) fn fold(&mut self, name: &str, expression: impl FnOnce(&[String]) -> String) {
        if self.view == View::Full {
            return self.node(name, &[]);
        }
        let operands = self.operands();
        let texts: Vec<String> = operands.iter().map(|value| self.text(*value)).collect();
        let from = self.union(&operands);
        let text = expression(&texts);
        for result in self.results() {
            self.sources
                .insert(result, Source::new(text.clone(), from.clone()));
        }
    }

    /// Draw a constant as a gray node in the full view, and as the literal `literal` in the simple view.
    pub(super) fn constant(&mut self, literal: String) {
        let [result] = self.results()[..] else { return };
        match self.view {
            View::Full => {
                let id = self.fresh("n");
                let label = quote(&format!("constant {literal}"));
                self.line(format!("{id} [label={label}, fillcolor=\"#f2f2f2\"];"));
                let text = query::name(self.program, result);
                self.sources
                    .insert(result, Source::new(text, vec![Anchor::node(id)]));
            }
            View::Simple => {
                self.sources
                    .insert(result, Source::new(literal, Vec::new()));
            }
        }
    }

    /// Draw a node `name` in the full view, and pass the operands on to the results in the simple view.
    ///
    /// A hidden statement draws nothing, and each result starts at the nodes
    /// of every operand. `texts` gives the text of each result. If it is
    /// `None`, each result takes the text of the operand that it continues.
    pub(super) fn hide(&mut self, name: &str, texts: Option<Vec<String>>) {
        if self.view == View::Full {
            return self.node(name, &[]);
        }
        let operands = self.operands();
        let from = self.union(&operands);
        let texts = texts.unwrap_or_else(|| self.inherited(&operands));
        for (result, text) in self.results().into_iter().zip(texts) {
            self.sources.insert(result, Source::new(text, from.clone()));
        }
    }

    /// Return the text of each result: the text of the operand of the same kind at the same position, or the short name.
    ///
    /// A gate continues its wires in order, and a measurement continues its
    /// wire, so each linear result takes the text of the linear operand that
    /// it continues.
    fn inherited(&self, operands: &[SSAValue]) -> Vec<String> {
        let mut used = vec![false; operands.len()];
        let mut texts = Vec::new();
        for result in self.results() {
            let kind = Kind::of(self.ty(result));
            let matching = (0..operands.len()).find(|at| {
                !used[*at] && kind != Kind::Classical && Kind::of(self.ty(operands[*at])) == kind
            });
            texts.push(match matching {
                Some(at) => {
                    used[at] = true;
                    self.text(operands[at])
                }
                // A new qubit has no name in the picture, so a gate on it shows only the gate.
                None if kind == Kind::Wire => String::new(),
                None => short(&query::name(self.program, result)),
            });
        }
        texts
    }

    /// Return the nodes of every value in `values`, each node once.
    pub(super) fn union(&self, values: &[SSAValue]) -> Vec<Anchor> {
        let mut from: Vec<Anchor> = Vec::new();
        for value in values {
            for anchor in self.source(*value).all() {
                if !from.contains(&anchor) {
                    from.push(anchor);
                }
            }
        }
        from
    }

    /// Draw an edge from each node of `value` to the node `to`.
    ///
    /// The edge has the style of the kind of `value`, and the full view
    /// labels it with the SSA name. If `cluster` names a box, the edge ends
    /// at the border of that box.
    pub(super) fn connect(&mut self, value: SSAValue, to: &str, cluster: Option<&str>) {
        let mut attributes = vec![Kind::of(self.ty(value)).style().to_string()];
        if self.view == View::Full {
            attributes.push(format!(
                "label={}",
                quote(&query::name(self.program, value))
            ));
        }
        if let Some(cluster) = cluster {
            attributes.push(format!("lhead={cluster}"));
        }
        for anchor in self.source(value).all() {
            let mut attributes = attributes.clone();
            if let Some(tail) = &anchor.cluster {
                attributes.push(format!("ltail={tail}"));
            }
            self.edge(format!(
                "{} -> {to} [{}];",
                anchor.node,
                attributes.join(", ")
            ));
        }
    }
}
