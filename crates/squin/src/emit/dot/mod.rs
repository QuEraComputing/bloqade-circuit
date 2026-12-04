//! Draw a squin kernel as a Graphviz graph, with one nested box for each nested graph.
//!
//! The emitter is a Kirin interpreter. [`EmitDot`] is its semantic key, and
//! [`DotEmitter`] is its engine. Each statement has an
//! `Interpretable<DotEmitter, EmitDot>` rule in `rules`, which draws the
//! statement in the chosen [`View`].
//!
//! The full view draws every statement, every port and every yield, and it
//! labels each edge with the SSA name of its value. The simple view draws the
//! gates, the allocations, the measurements and the control flow boxes. It
//! folds constants and classical expressions into the labels, such as
//! `rz(0.25)` or `if bits[0] = 1`, and it shows a borrowed element as `r[i]`.
//!
//! The emitter skips the verifier, so it also draws a program that breaks a
//! rule. Run `dot -Tsvg` from Graphviz on the output to get a picture.

mod boxes;
mod draw;
mod engine;
mod rules;
mod source;

use kirin_interpreter::dialect::{Interpretable, SemanticKey, SparseForwardShape};

use crate::ir::{Language, Program, SquinStage};
pub use engine::DotEmitter;

/// Name the interpretation that draws each statement as Graphviz nodes and edges.
pub struct EmitDot;

impl SemanticKey for EmitDot {
    type Shape = SparseForwardShape;
}

/// Choose how much of the kernel the emitter draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// Draw the gates, the qubit flow and the control flow boxes.
    #[default]
    Simple,
    /// Draw every statement, port and yield, with the SSA name on each edge.
    Full,
}

/// Tell why the emitter cannot draw a function.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DotError {
    #[error("The pipeline has no stage named {0}.")]
    UnknownStage(String),
    #[error("The stage has no function named @{0}.")]
    UnknownFunction(String),
    #[error("The emitter cannot draw {0}.")]
    Unsupported(String),
    #[error(transparent)]
    Interpreter(#[from] kirin_interpreter::InterpreterError),
}

/// Write the function `function` of the stage `stage` as a Graphviz `digraph`.
pub fn emit(
    pipeline: &Program,
    stage: &str,
    function: &str,
    view: View,
) -> Result<String, DotError> {
    let unknown = || DotError::UnknownStage(stage.to_string());
    let id = pipeline.stage_by_name(stage).ok_or_else(unknown)?;
    let missing = || DotError::UnknownFunction(function.to_string());
    let staged = pipeline
        .resolve_staged_function(function, id)
        .ok_or_else(missing)?;
    match pipeline.stage(id).ok_or_else(unknown)? {
        SquinStage::Kernel(program) => draw(DotEmitter::new(program, id, view), staged, function),
    }
}

/// Draw the kernel graph of the one specialization of `staged`.
fn draw<'a, L>(
    mut emitter: DotEmitter<'a, L>,
    staged: kirin::prelude::StagedFunction,
    function: &str,
) -> Result<String, DotError>
where
    L: Language + Interpretable<DotEmitter<'a, L>, EmitDot>,
{
    let program = emitter.program;
    let missing = || DotError::UnknownFunction(function.to_string());
    let info = program
        .staged_function_arena()
        .get(staged)
        .ok_or_else(missing)?;
    let [specialization] = crate::ir::query::live(info)[..] else {
        let count = crate::ir::query::live(info).len();
        return Err(DotError::Unsupported(format!(
            "a function with {count} specializations"
        )));
    };
    let definition = *specialization.definition();
    let Some(kernel) = definition.definition(program).kernel() else {
        return Err(DotError::Unsupported(format!(
            "@{function}, which is no kernel"
        )));
    };
    let params: Vec<String> = kernel
        .sig
        .params()
        .iter()
        .map(ToString::to_string)
        .collect();
    let title = format!("@{function}({}) -> {}", params.join(", "), kernel.sig.ret());
    emitter.kernel(kernel.body)?;
    Ok(emitter.finish(&title))
}
