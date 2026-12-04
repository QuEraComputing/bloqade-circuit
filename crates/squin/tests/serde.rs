//! Check that a squin pipeline survives a JSON round trip behind the `serde` feature.

#![cfg(feature = "serde")]

use kirin::prelude::*;
use squin::SquinStage;
use squin::{Program, verify};

/// Parse `text`, write it as JSON, read the JSON back, and return the restored pipeline.
fn json_roundtrip(text: &str) -> (Program, Program) {
    let mut program = Program::new();
    program.parse(text).expect("the kernel parses");
    let json = serde_json::to_string(&program).expect("the pipeline serializes to JSON");
    let restored: Program = serde_json::from_str(&json).expect("the JSON restores the pipeline");
    (program, restored)
}

#[test]
fn every_example_prints_the_same_text_after_a_json_round_trip() {
    let examples = [
        include_str!("../examples/rz_injection.kirin"),
        include_str!("../examples/bell.kirin"),
        include_str!("kernels/grid_pair.kirin"),
        include_str!("kernels/address_loop.kirin"),
        include_str!("kernels/phase_folding.kirin"),
        include_str!("kernels/calls.kirin"),
    ];
    for text in examples {
        let (program, restored) = json_roundtrip(text);
        assert_eq!(program.sprint(), restored.sprint());
        let stage = restored.stage_by_name("kernel").unwrap();
        assert!(verify(restored.stage(stage).and_then(SquinStage::squin).unwrap()).is_ok());
    }
}

#[test]
fn a_restored_kernel_writes_the_same_ppvm_text() {
    let (program, restored) = json_roundtrip(include_str!("../examples/rz_injection.kirin"));
    let emit = |program: &Program| squin::emit::ppvm::emit(program, "kernel", "main").unwrap();
    assert_eq!(emit(&program), emit(&restored));
}
