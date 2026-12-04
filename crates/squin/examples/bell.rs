//! Parse, verify, optimize and emit the Bell circuit.

use std::error::Error;

use kirin::prelude::*;
use squin::emit::ppvm;
use squin::rewrite::passes;
use squin::{Program, SquinStage, verify};

fn main() -> Result<(), Box<dyn Error>> {
    // Rust embeds the source at compile time, so the executable needs no input file.
    let mut pipeline = Program::new();
    pipeline.parse(include_str!("bell.kirin"))?;
    let stage = pipeline
        .stage_by_name("kernel")
        .ok_or("The program has no @kernel stage.")?;
    if let Err(violations) = verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap()) {
        return Err(format!("{violations:?}").into());
    }

    println!("Before optimization:\n{}", pipeline.sprint());
    let rewrites = passes::optimize(&mut pipeline, stage)?;
    println!("The rewrite count is {rewrites}.");
    println!("After optimization:\n{}", pipeline.sprint());

    let program = ppvm::emit(&pipeline, "kernel", "main")?;
    println!("ppvm program:\n{program}");
    Ok(())
}
