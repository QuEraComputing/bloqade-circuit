//! Use Kirin's pipeline and run one Squin rewrite pass explicitly.

use kirin::prelude::*;
use squin::ir::query;
use squin::rewrite::passes::cancel_gates;
use std::error::Error;

use squin::verify;
use squin::{Program, SquinStage};

fn main() -> Result<(), Box<dyn Error>> {
    // Squin supplies the language that this Kirin stage stores.
    let mut pipeline = Program::new();
    pipeline.parse(include_str!("bell.kirin"))?;
    let stage = pipeline.stage_by_name("kernel").expect("The stage exists.");
    let program = pipeline
        .stage(stage)
        .and_then(SquinStage::squin)
        .expect("The stage has a program.");
    verify(program).map_err(|violations| format!("{violations:?}"))?;

    for function in query::functions(program) {
        let root = query::kernel_graph(program, function).expect("Every function is a kernel.");
        for graph in query::nested_graphs(program, root) {
            let nodes = graph.expect_info(program).nodes().count();
            println!("The graph has {nodes} nodes.");
        }
    }

    println!("Before cancellation:\n{}", pipeline.sprint());
    let pairs = cancel_gates(&mut pipeline, stage)?;
    assert_eq!(pairs, 1);

    // A pass changes the program, so the caller verifies the resulting stage again.
    let program = pipeline
        .stage(stage)
        .and_then(SquinStage::squin)
        .expect("The pass returned the stage.");
    verify(program).map_err(|violations| format!("{violations:?}"))?;
    println!("The number of removed inverse gate pairs is {pairs}.");
    println!("After cancellation:\n{}", pipeline.sprint());
    Ok(())
}
