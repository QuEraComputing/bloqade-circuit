//! Write a squin function as a program for ppvm, QuEra's circuit simulator.
//!
//! ppvm runs programs on vihaco, a stack machine with a `cpu` component for
//! classical work and a `circuit` component for quantum instructions. The
//! emitter writes `.sst` source text, and the `ppvm` feature turns that text
//! into `.ssb` bytecode through `ppvm_vihaco`. The emitter runs nothing.
//!
//! The emitter is a Kirin interpreter. [`EmitPpvm`] is its semantic key, and
//! [`PpvmEmitter`] is its engine. Each statement has an
//! `Interpretable<PpvmEmitter, EmitPpvm>` rule in `rules`, and the derived
//! `Interpretable` of the wrapper enums dispatches to it. A value of the
//! engine is symbolic: it names the CPU slots that hold a classical value.
//!
//! The emitter verifies the stage and runs the address analysis, which fixes
//! the qubit index of most wires. The cell wire of a `tensor.update` at
//! coordinates known only at run time gets its qubit index from a register
//! table at run time. A rule that owns a body walks that body once and writes labels and
//! branches around it, so a loop body appears once in the program.
//!
//! ppvm records the outcomes in the order that the program measures. The
//! emitter walks each graph with `query::graph_order`, so two measurements
//! that share no value keep their order in the graph's node list. For a
//! parsed program, that is the text order. `rewrite::inline` adds the nodes
//! of a callee at the end of the node list, so after inlining, read each
//! outcome through its `MeasurementResult` value.

mod engine;
mod error;
mod flow;
mod locals;
mod moves;
mod operand;
mod quantum;
mod rules;
mod source;
mod table;
mod trace;

use kirin_interpreter::dialect::{SemanticKey, SparseForwardShape};

use crate::analysis::address;
use crate::ir::{Program, query};
use crate::verify::verify;
pub use engine::PpvmEmitter;
pub use error::PpvmError;

/// Name the interpretation that writes ppvm instructions for each statement.
pub struct EmitPpvm;

impl SemanticKey for EmitPpvm {
    type Shape = SparseForwardShape;
}

/// Write the function `function` of the stage `stage` as ppvm `.sst` source text.
pub fn emit(pipeline: &Program, stage: &str, function: &str) -> Result<String, PpvmError> {
    let unknown = || PpvmError::UnknownStage(stage.to_string());
    let id = pipeline.stage_by_name(stage).ok_or_else(unknown)?;
    let program = pipeline.stage(id).ok_or_else(unknown)?;
    let program = program.squin().ok_or_else(|| {
        PpvmError::Unsupported(format!("the stage @{stage}, whose language is no `Squin`"))
    })?;
    verify(program).map_err(PpvmError::Invalid)?;
    let addresses = address::analyze(pipeline, stage, function)?;
    let body = query::kernel_graph(program, addresses.definition()).ok_or_else(|| {
        PpvmError::Unsupported(format!("the function @{function}, which is no kernel"))
    })?;
    let mut emitter = PpvmEmitter::new(program, id, &addresses);
    emitter.graph(body)?;
    // ppvm reads the measurement record, so the kernel's return value is unused.
    emitter.line("cpu::cpu.ret 0".to_string());
    Ok(emitter.finish())
}

/// Write the function `function` of the stage `stage` as ppvm `.ssb` bytecode.
///
/// The function writes the `.sst` text first. ppvm's own encoder then
/// resolves its labels and types and packs the instructions.
#[cfg(feature = "ppvm")]
pub fn bytecode(pipeline: &Program, stage: &str, function: &str) -> Result<Vec<u8>, PpvmError> {
    let text = emit(pipeline, stage, function)?;
    ppvm_vihaco::bytecode::compile_to_bytes(&text)
        .map_err(|error| PpvmError::Bytecode(format!("{error:#}")))
}
