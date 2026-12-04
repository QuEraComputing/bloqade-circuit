//! Draw the box of a `for` or a `while` around its loop graph.
//!
//! The full view draws a dotted edge from the yield back to each carried
//! port, which stands for the next run. The simple view names the loop in
//! the box label, such as `for i in 0..3` or `repeat until m = 0`.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use super::control::{names, title, values};
use crate::emit::dot::boxes::OUTER;
use crate::emit::dot::source::Anchor;
use crate::emit::dot::{DotEmitter, DotError, EmitDot, View};
use crate::ir::dialects::control::{For, While};
use crate::ir::{Language, query};

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for For {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        let results = values(&self.results);
        let [start, end, step] = [self.start, self.end, self.step].map(|value| emitter.text(value));
        let texts: Vec<String> = self
            .inputs
            .iter()
            .map(|value| emitter.text(*value))
            .collect();
        let (cluster, tail) = emitter.boxed(OUTER, |emitter, cluster| {
            let anchor = (emitter.view == View::Simple).then(|| emitter.point());
            let inputs: Vec<SSAValue> = std::iter::once(self.start)
                .chain(self.inputs.iter().copied())
                .collect();
            let ports = emitter.enter(self.body, &inputs, true);
            let index = query::ports(emitter.program, self.body)[0];
            let mut label = format!("for {}", title(emitter, "", self.body).trim());
            if let Some(anchor) = &anchor {
                emitter.sources.remove(&index);
                for bound in [self.start, self.end, self.step] {
                    emitter.connect(bound, anchor, Some(cluster));
                }
                let index = emitter.text(index);
                label = format!("for {index} in {start}..{end}");
                if step != "1" {
                    label = format!("{label} step {step}");
                }
            } else {
                for bound in [self.end, self.step] {
                    emitter.connect(bound, &ports[0], None);
                }
                label = format!("{label} -> {}", names(emitter, &results));
            }
            emitter.graph(self.body)?;
            let tail = match emitter.leave(self.body, "yield") {
                Some(last) => {
                    let values = &query::ports(emitter.program, self.body)[1..];
                    emitter.back(&last, &ports[1..=results.len()], values);
                    last
                }
                None => anchor.unwrap_or_default(),
            };
            Ok((label, tail))
        })?;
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

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for While {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        let results = values(&self.results);
        let texts: Vec<String> = self
            .inputs
            .iter()
            .map(|value| emitter.text(*value))
            .collect();
        let (cluster, tail) = emitter.boxed(OUTER, |emitter, _| {
            let anchor = (emitter.view == View::Simple).then(|| emitter.point());
            let ports = emitter.enter(self.body, &self.inputs, true);
            emitter.graph(self.body)?;
            let yields = query::yields(emitter.program, self.body);
            let stop = yields
                .first()
                .map(|flag| emitter.text(*flag))
                .unwrap_or_default();
            match emitter.leave(self.body, "yield: stop flag first") {
                Some(last) => {
                    let values = query::ports(emitter.program, self.body);
                    emitter.back(&last, &ports[..results.len().min(ports.len())], &values);
                    let label = format!(
                        "while {} -> {}",
                        title(emitter, "", self.body).trim(),
                        names(emitter, &results)
                    );
                    Ok((label, last))
                }
                None => Ok((format!("repeat until {stop}"), anchor.unwrap_or_default())),
            }
        })?;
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
