//! Draw the kernel, the calls and the box of an `if`.
//!
//! Each control flow statement becomes a box around its graphs. In the full
//! view, the inputs enter at the port ovals and the results leave from the
//! yield node. In the simple view, an edge runs straight from an outer node
//! to the inner node that reads it, and the results leave from the border.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::boxes::{INNER, OUTER};
use crate::emit::dot::source::{Anchor, quote};
use crate::emit::dot::{DotEmitter, DotError, EmitDot, View};
use crate::ir::dialects::control::If;
use crate::ir::dialects::kernel::Kernel;
use crate::ir::types::SquinType;
use crate::ir::{Language, query};

/// Draw nothing, because `emit` draws the kernel graph itself.
impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Kernel {
    fn interpret(&self, _emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        Ok(())
    }
}

/// Draw a call as one node, such as `call @prep`, with an edge from each argument.
impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot>
    for kirin_function::CallNamed<SquinType>
{
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        let label = format!("call {}", crate::emit::callee(emitter.program, self));
        emitter.node(&label, &[]);
        Ok(())
    }
}

rules! {
    kirin_function::CallFunction<SquinType> => |_this, emitter| emitter.node("call", &[]);
    kirin_function::CallStaged<SquinType> => |_this, emitter| emitter.node("call", &[]);
    kirin_function::CallSpecialized<SquinType> => |_this, emitter| emitter.node("call", &[]);
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for If {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        let results = values(&self.results);
        let condition = emitter.text(self.condition);
        let (cluster, tail) = emitter.boxed(OUTER, |emitter, cluster| {
            let mut tail = match emitter.view {
                View::Full => {
                    let id = emitter.fresh("n");
                    let label = "condition";
                    emitter.line(format!(
                        "{id} [label={}, shape=diamond, fillcolor=\"#f2f2f2\"];",
                        quote(label)
                    ));
                    emitter.connect(self.condition, &id, None);
                    id
                }
                View::Simple => {
                    let id = emitter.point();
                    emitter.connect(self.condition, &id, Some(cluster));
                    id
                }
            };
            let mut row = Vec::new();
            for (word, arm) in [("then", self.then_body), ("else", self.else_body)] {
                let (_, last) = emitter.boxed(INNER, |emitter, _| {
                    if emitter.view == View::Simple {
                        emitter.point();
                    }
                    let ports = emitter.enter(arm, &self.inputs, false);
                    // An invisible edge puts the condition above the ports of each arm.
                    for port in &ports {
                        emitter.edge(format!("{tail} -> {port} [style=invis];"));
                    }
                    row.extend(ports);
                    emitter.graph(arm)?;
                    Ok((title(emitter, word, arm), emitter.leave(arm, "yield")))
                })?;
                if let (Some(last), "then") = (last, word) {
                    tail = last;
                }
            }
            // The ports of both arms share one row, so the arms sit side by side.
            if row.len() > 1 {
                emitter.line(format!("{{ rank=same; {}; }}", row.join("; ")));
            }
            let label = match emitter.view {
                View::Full => format!("if -> {}", names(emitter, &results)),
                View::Simple => format!("if {condition}"),
            };
            Ok((label, tail))
        })?;
        let yields = query::yields(emitter.program, self.then_body);
        let texts = yields.iter().map(|value| emitter.text(*value)).collect();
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

/// Return the title of a graph box: `word`, and in the full view the graph name, such as `then ^fix`.
pub(super) fn title<L: Language>(
    emitter: &DotEmitter<'_, L>,
    word: &str,
    graph: DiGraph,
) -> String {
    match (emitter.view, query::graph_name(emitter.program, graph)) {
        (View::Full, Some(name)) => format!("{word} ^{name}"),
        _ => word.to_string(),
    }
}

/// Return the SSA names of `values` joined by commas, such as `%t2, %k2`.
pub(super) fn names<L: Language>(emitter: &DotEmitter<'_, L>, values: &[SSAValue]) -> String {
    let names: Vec<String> = values
        .iter()
        .map(|value| query::name(emitter.program, *value))
        .collect();
    names.join(", ")
}

pub(super) fn values(results: &[ResultValue]) -> Vec<SSAValue> {
    results.iter().map(|result| (*result).into()).collect()
}
