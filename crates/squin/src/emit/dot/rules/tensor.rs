//! Draw `tensor.update` as a box around its graph.
//!
//! Each tensor sends its selected cells into the graph, and each tensor result
//! continues from the yields of its cells. An extra input enters the graph
//! like a cell, and an extra result continues from the yield at its position.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::boxes::OUTER;
use crate::emit::dot::source::{Anchor, Source};
use crate::emit::dot::{DotEmitter, DotError, EmitDot, View};
use crate::ir::dialects::tensor::{Selection, TensorUpdate};
use crate::ir::query;

impl<'a> Interpretable<DotEmitter<'a>, EmitDot> for TensorUpdate {
    fn interpret(&self, emitter: &mut DotEmitter<'a>) -> Result<(), DotError> {
        match emitter.view {
            View::Simple => simple(self, emitter),
            View::Full => full(self, emitter),
        }
    }
}

/// Return the label text of each cell of `selection`, such as `i, 2`.
fn labels(emitter: &DotEmitter<'_>, selection: &Selection<'_>) -> Vec<String> {
    let text = |cell: &[SSAValue]| {
        let texts: Vec<String> = cell.iter().map(|index| emitter.text(*index)).collect();
        texts.join(", ")
    };
    selection.cells().map(text).collect()
}

/// Draw no box: each port stands for its cell, such as `r[i]`, and each tensor result records the yields of its cells.
fn simple(update: &TensorUpdate, emitter: &mut DotEmitter<'_>) -> Result<(), DotError> {
    let ports = query::ports(emitter.program, update.body);
    let mut drawn = Vec::new();
    for selection in update.selections() {
        let tensor = emitter.source(selection.tensor);
        let labels = labels(emitter, &selection);
        let keys: Vec<Option<String>> = labels
            .iter()
            .map(|label| {
                let values = label.split(", ").map(str::parse::<u64>);
                let values = values.collect::<Result<Vec<_>, _>>().ok()?;
                Some(selection.shape.offset(&values)?.to_string())
            })
            .collect();
        for (k, (label, key)) in labels.iter().zip(&keys).enumerate() {
            let from = key
                .as_ref()
                .map_or_else(|| tensor.all(), |key| tensor.element(key));
            let source = Source::new(format!("{}[{label}]", tensor.text), from);
            emitter.sources.insert(ports[selection.first + k], source);
        }
        drawn.push((selection, tensor, keys));
    }
    let count = update.cell_count();
    for (port, input) in ports.iter().skip(count).zip(&update.inputs) {
        let source = emitter.source(*input);
        emitter.sources.insert(*port, source);
    }
    emitter.graph(update.body)?;
    let yields = query::yields(emitter.program, update.body);
    for (output, value) in update.outputs.iter().zip(yields.iter().skip(count)) {
        let source = emitter.source(*value);
        emitter.sources.insert((*output).into(), source);
    }
    for (selection, mut tensor, keys) in drawn {
        let start = selection.first.min(yields.len());
        let end = (selection.first + keys.len()).min(yields.len());
        let cells = &yields[start..end];
        if keys.iter().all(Option::is_some) {
            for (value, key) in cells.iter().zip(keys.into_iter().flatten()) {
                tensor.put(key, emitter.source(*value).all());
            }
        } else {
            let mut from = tensor.all();
            from.extend(emitter.union(cells));
            tensor = Source::new(tensor.text, from);
        }
        emitter.sources.insert(selection.result.into(), tensor);
    }
    Ok(())
}

/// Draw a box with a port oval for each cell and extra input, and an edge from each coordinate to its port.
fn full(update: &TensorUpdate, emitter: &mut DotEmitter<'_>) -> Result<(), DotError> {
    let selections = update.selections();
    let (cluster, tail) = emitter.boxed(OUTER, |emitter, _| {
        let mut inputs = Vec::new();
        for selection in &selections {
            inputs.extend(std::iter::repeat_n(selection.tensor, selection.count()));
        }
        inputs.extend(&update.inputs);
        let nodes = emitter.enter(update.body, &inputs, false);
        let mut groups = Vec::new();
        for selection in &selections {
            for (k, cell) in selection.cells().enumerate() {
                for index in cell {
                    if let Some(port) = nodes.get(selection.first + k) {
                        emitter.connect(*index, port, None);
                    }
                }
            }
            let cells: Vec<String> = labels(emitter, selection)
                .iter()
                .map(|label| format!("({label})"))
                .collect();
            groups.push(format!("[{}]", cells.join(", ")));
        }
        emitter.graph(update.body)?;
        let tail = emitter.leave(update.body, "yield").unwrap();
        for selection in &selections {
            emitter.connect(selection.tensor, &tail, None);
        }
        Ok((format!("tensor.update {}", groups.join(", ")), tail))
    })?;
    let results: Vec<SSAValue> = update
        .results
        .iter()
        .chain(&update.outputs)
        .map(|result| (*result).into())
        .collect();
    let texts = results.iter().map(|value| emitter.text(*value)).collect();
    emitter.leave_box(
        &results,
        Anchor {
            node: tail,
            cluster: Some(cluster),
        },
        texts,
    );
    Ok(())
}
