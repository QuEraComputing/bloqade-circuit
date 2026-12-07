//! Draw `tensor.update` as a box around its graph.
//!
//! An extra input enters the graph like a cell, and an extra result
//! continues from the yield at its position.

use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::boxes::OUTER;
use crate::emit::dot::source::{Anchor, Source};
use crate::emit::dot::{DotEmitter, DotError, EmitDot, View};
use crate::ir::dialects::tensor::TensorUpdate;
use crate::ir::query;

impl<'a> Interpretable<DotEmitter<'a>, EmitDot> for TensorUpdate {
    fn interpret(&self, emitter: &mut DotEmitter<'a>) -> Result<(), DotError> {
        let mut tensor = emitter.source(self.tensor);
        let ports = query::ports(emitter.program, self.body);
        let coordinates: Vec<Vec<String>> = self
            .cells()
            .map(|cell| cell.iter().map(|index| emitter.text(*index)).collect())
            .collect();
        let labels: Vec<String> = coordinates.iter().map(|cell| cell.join(", ")).collect();
        if emitter.view == View::Simple {
            let keys: Vec<_> = coordinates
                .iter()
                .map(|cell| {
                    let values = cell
                        .iter()
                        .map(|value| value.parse::<u64>())
                        .collect::<Result<Vec<_>, _>>()
                        .ok()?;
                    let offset = self.shape.offset(&values)?;
                    Some(offset.to_string())
                })
                .collect();
            for (port, input) in ports.iter().skip(keys.len()).zip(&self.inputs) {
                let source = emitter.source(*input);
                emitter.sources.insert(*port, source);
            }
            for ((port, label), key) in ports.into_iter().zip(&labels).zip(&keys) {
                let from = key
                    .as_ref()
                    .map_or_else(|| tensor.all(), |key| tensor.element(key));
                emitter
                    .sources
                    .insert(port, Source::new(format!("{}[{label}]", tensor.text), from));
            }
            emitter.graph(self.body)?;
            let yields = query::yields(emitter.program, self.body);
            let (yields, extra) = yields.split_at(keys.len().min(yields.len()));
            for (output, value) in self.outputs.iter().zip(extra) {
                let source = emitter.source(*value);
                emitter.sources.insert((*output).into(), source);
            }
            if keys.iter().all(Option::is_some) {
                for (value, key) in yields.iter().zip(keys.into_iter().flatten()) {
                    tensor.put(key, emitter.source(*value).all());
                }
            } else {
                let mut from = tensor.all();
                from.extend(emitter.union(yields));
                tensor = Source::new(tensor.text, from);
            }
            emitter.sources.insert(self.result.into(), tensor);
            return Ok(());
        }
        let (cluster, tail) = emitter.boxed(OUTER, |emitter, _| {
            let mut inputs = vec![self.tensor; labels.len()];
            inputs.extend(&self.inputs);
            let nodes = emitter.enter(self.body, &inputs, false);
            for (cell, port) in self.cells().zip(nodes) {
                for index in cell {
                    emitter.connect(*index, &port, None);
                }
            }
            emitter.graph(self.body)?;
            let tail = emitter.leave(self.body, "yield").unwrap();
            emitter.connect(self.tensor, &tail, None);
            Ok((
                format!(
                    "tensor.update [{}]",
                    labels
                        .iter()
                        .map(|s| format!("({s})"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                tail,
            ))
        })?;
        let results: Vec<_> = std::iter::once(self.result)
            .chain(self.outputs.iter().copied())
            .map(Into::into)
            .collect();
        let mut texts = vec![tensor.text];
        texts.extend(self.inputs.iter().map(|input| emitter.text(*input)));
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
}
