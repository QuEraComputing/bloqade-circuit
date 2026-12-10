//! Check the phase-folding pass against a state-vector simulator.

#[path = "../common/mod.rs"]
mod common;

use kirin::prelude::*;
use squin::SquinStage;
use squin::rewrite::passes::fold_phases;
use squin::{Program, verify};

mod groups;
mod random;
mod simulator;

use simulator::{same_up_to_phase, state};

/// Return the text of a kernel on the qubits `%a0`, `%b0` and `%c0` with `body`.
///
/// `body` must leave the qubits `%a`, `%b` and `%c`. The kernel puts each qubit
/// in an equal superposition first, so that a wrong relative phase shows.
fn program(body: &str) -> String {
    format!(
        "stage @kernel fn @main() -> Int;
specialize @kernel fn @main() -> Int digraph ^main() {{
  %x = constant 0.1 -> Float;
  %y = constant 0.35 -> Float;
  %qa = alloc;
  %qb = alloc;
  %qc = alloc;
  %a0 = h %qa;
  %b0 = h %qb;
  %c0 = h %qc;
{body}
  free %a;
  free %b;
  free %c;
  %n = constant 0 -> Int;
  yield %n;
}}
"
    )
}

/// Run the pass on the kernel and return the number of removed gates and the new text.
///
/// The test fails if the verifier rejects the result, or if the result
/// prepares another state.
fn fold(body: &str) -> (usize, String) {
    let text = program(body);
    let mut pipeline = common::check(&text).expect("the kernel is valid");
    let before = state(&pipeline);
    let stage = pipeline.stage_by_name("kernel").unwrap();
    let removed = fold_phases(&mut pipeline, stage).expect("the pass succeeds");
    assert!(verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap()).is_ok());
    let folded = pipeline.sprint();
    let after = state(&pipeline);
    assert!(same_up_to_phase(&before, &after), "{folded}");
    (removed, folded)
}

/// Count the statements of the text that apply `name`, such as `t`.
fn count(text: &str, name: &str) -> usize {
    text.matches(&format!("= {name} ")).count() + text.matches(&format!("= {name}(")).count()
}
