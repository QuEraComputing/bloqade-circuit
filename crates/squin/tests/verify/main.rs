//! Check the verifier rules on small kernels.

#[path = "../common/mod.rs"]
mod common;

use kirin::prelude::*;
use squin::SquinStage;
use squin::{Rule, Squin, Violation, verify};

mod branches;
mod linearity;
mod loops;
mod scope;
mod types;

/// Verify the kernel and return the rule of each violation.
fn rules(parameters: &str, body: &str) -> Vec<Rule> {
    violations(parameters, body)
        .into_iter()
        .map(|violation| violation.rule())
        .collect()
}

fn violations(parameters: &str, body: &str) -> Vec<Violation> {
    let pipeline = common::kernel(parameters, body);
    let stage: &StageInfo<Squin> = pipeline
        .stages()
        .next()
        .and_then(SquinStage::squin)
        .expect("the kernel has a stage");
    verify(stage).err().unwrap_or_default()
}

/// Verify the full program `text` and return each violation.
fn text_violations(text: &str) -> Vec<Violation> {
    match common::check(text) {
        Ok(_) => Vec::new(),
        Err(common::Rejected::Invalid(found)) => found,
        Err(error) => panic!("{error:?}\n{text}"),
    }
}

/// Wrap `body` in a kernel that owns the register `%r0` of 2 qubits.
fn with_register(body: &str) -> String {
    format!(
        "%n = constant 2 -> Int;
         %len = constant 2 -> u64;
         %i = constant 0 -> u64;
         %j = constant 1 -> u64;
         %r0 = alloc_register(2) -> Array[Qubit; 2];
         {body}
         yield %n;"
    )
}
