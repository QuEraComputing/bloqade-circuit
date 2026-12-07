//! Describe where the drawing of a value starts, and how each kind of value looks.

use crate::ir::types::{Element, SquinType};

/// Name a drawn node that an edge can start at.
///
/// `cluster` holds the box of a control flow statement when the edge stands
/// for one of its results. Graphviz then cuts the edge at the border of that
/// box, so the edge leaves the box as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Anchor {
    pub(super) node: String,
    pub(super) cluster: Option<String>,
}

impl Anchor {
    /// Return an anchor at the node `node` outside any box.
    pub(super) fn node(node: String) -> Self {
        Self {
            node,
            cluster: None,
        }
    }
}

/// Hold the drawing of one SSA value: its text in labels and the nodes that its edges start at.
///
/// In the full view, `text` is the SSA name and `from` holds the one node
/// that defines the value. In the simple view, a folded value such as
/// `bits[0] = 1` has the expression as its `text` and the nodes of its
/// operands in `from`. A constant has its literal as its `text` and no node.
///
/// A register in the simple view also keeps, in `elements`, the nodes of each
/// element that a `release` put back, such as the `h` gate of `r[0]`. A
/// later `borrow` of that element then starts at the gate on that element,
/// and an edge from the whole register starts at every node in `from` and
/// `elements`.
#[derive(Clone, Debug, Default)]
pub(super) struct Source {
    pub(super) text: String,
    pub(super) from: Vec<Anchor>,
    pub(super) elements: Vec<(String, Vec<Anchor>)>,
}

impl Source {
    /// Return a drawing with the label text `text` that the anchors `from` produce.
    pub(super) fn new(text: String, from: Vec<Anchor>) -> Self {
        Self {
            text,
            from,
            elements: Vec::new(),
        }
    }

    /// Return every node that an edge from this value starts at, each node once.
    pub(super) fn all(&self) -> Vec<Anchor> {
        let mut all: Vec<Anchor> = Vec::new();
        let elements = self.elements.iter().flat_map(|(_, from)| from);
        for anchor in self.from.iter().chain(elements) {
            if !all.contains(anchor) {
                all.push(anchor.clone());
            }
        }
        all
    }

    /// Return the nodes of the element `index`, or the nodes of the whole register if no `release` put that element back.
    pub(super) fn element(&self, index: &str) -> Vec<Anchor> {
        let found = self.elements.iter().find(|(key, _)| key == index);
        found.map_or_else(|| self.from.clone(), |(_, from)| from.clone())
    }

    /// Record that the element `index` now ends at the nodes `from`.
    pub(super) fn put(&mut self, index: String, from: Vec<Anchor>) {
        self.elements.retain(|(key, _)| *key != index);
        self.elements.push((index, from));
    }
}

/// Sort a value by the style of its edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Wire,
    Register,
    Slot,
    Classical,
}

impl Kind {
    /// Return the kind of a value of type `ty`, which picks the color of its edges.
    pub(super) fn of(ty: SquinType) -> Self {
        match ty {
            SquinType::Wire => Kind::Wire,
            SquinType::Tensor(tensor) if tensor.element == Element::Wire => Kind::Register,
            SquinType::Slot => Kind::Slot,
            _ => Kind::Classical,
        }
    }

    /// Return the Graphviz attributes of an edge that carries a value of this kind.
    ///
    /// A wire is blue, a register is purple, a slot is dotted, and a
    /// classical value is a thin gray line.
    pub(super) fn style(self) -> &'static str {
        match self {
            Kind::Wire => "color=\"#2e86c1\", penwidth=1.4",
            Kind::Register => "color=\"#8e44ad\", penwidth=1.4",
            Kind::Slot => "color=\"#999999\", style=dotted",
            Kind::Classical => "color=\"#999999\"",
        }
    }
}

/// Return `text` as a quoted Graphviz string.
pub(super) fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Return the short name of a value for the simple view, such as `r` for `%r3`.
///
/// The name drops the `%` and the digits and underscores at its end, because
/// a picture shows one qubit or one result where the text has many versions.
/// A name of digits only, such as `%4`, keeps its digits.
pub(super) fn short(name: &str) -> String {
    let name = name.trim_start_matches('%');
    let stem = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_');
    match stem.is_empty() {
        true => name.to_string(),
        false => stem.to_string(),
    }
}
