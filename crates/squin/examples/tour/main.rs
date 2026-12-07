//! Show the squin pipeline step by step with colored output, for a terminal recording.
//!
//! `tour kernel FILE` prints a kernel, `tour show FILE` prints a hand-written
//! Python squin view of it, `tour verify FILE` runs the verifier, `tour
//! optimize FILE` runs the rewrites, and `tour emit FILE OUT` writes ppvm text
//! to `OUT` and prints it.

use std::error::Error;

use kirin::prelude::*;
use squin::ir::query;
use squin::rewrite::passes;
use squin::{Program, SquinStage};
use squin::{Squin, verify};

mod kirin_text;
mod paint;
mod python;
mod sst;

use kirin_text::show_kirin;
use paint::{header, paint};
use python::show_python;
use sst::show_sst;

/// Hold a parsed program with the stage of its kernel.
type Parsed = (Program, CompileStage);

fn parse(path: &str) -> Result<Parsed, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)?;
    let mut pipeline = Program::new();
    pipeline
        .parse(&text)
        .map_err(|error| format!("{error:?}"))?;
    let stage = pipeline
        .stage_by_name("kernel")
        .ok_or("The program has no @kernel stage.")?;
    Ok((pipeline, stage))
}

/// Count the gates in every graph of `stage`.
fn gate_count(stage: &StageInfo<Squin>) -> usize {
    query::all_graphs(stage)
        .into_iter()
        .flat_map(|graph| graph.expect_info(stage).nodes().collect::<Vec<_>>())
        .filter(|node| matches!(node.definition(stage), Squin::Gate(_)))
        .count()
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [command, path, rest @ ..] = &arguments[..] else {
        return Err("usage: tour kernel|show|verify|optimize|emit FILE [OUT]".into());
    };
    match command.as_str() {
        "kernel" => {
            header(&format!("squin kernel: {path}"));
            show_kirin(&std::fs::read_to_string(path)?);
        }
        "show" => {
            header(&format!(
                "{path}: the kernel in Python squin, written by hand"
            ));
            show_python(&std::fs::read_to_string(path)?);
        }
        "verify" => {
            header(&format!("squin::verify {path}"));
            let (pipeline, stage) = parse(path)?;
            match verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap()) {
                Ok(()) => println!(
                    "{}",
                    paint("1;38;5;114", "OK: the kernel satisfies every rule")
                ),
                Err(violations) => {
                    for violation in violations {
                        let rule = paint("1;38;5;203", &format!("[{:?}]", violation.rule()));
                        println!("{rule} {violation}");
                    }
                }
            }
        }
        "optimize" => {
            let (mut pipeline, stage) = parse(path)?;
            let before = gate_count(pipeline.stage(stage).and_then(SquinStage::squin).unwrap());
            let rewrites = passes::optimize(&mut pipeline, stage)?;
            verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap())
                .map_err(|v| format!("{v:?}"))?;
            let after = gate_count(pipeline.stage(stage).and_then(SquinStage::squin).unwrap());
            header("squin::rewrite::passes::optimize");
            let summary = format!(
                "{rewrites} rewrites: {before} gates -> {after} gates, and the result verifies"
            );
            println!("{}\n", paint("1;38;5;114", &summary));
            show_kirin(&pipeline.sprint());
        }
        "emit" => {
            let (pipeline, _) = parse(path)?;
            let text = squin::emit::ppvm::emit(&pipeline, "kernel", "main")?;
            if let [out, ..] = rest {
                std::fs::write(out, &text)?;
            }
            header(&format!("squin::emit::ppvm::emit {path}"));
            show_sst(&text);
        }
        other => return Err(format!("unknown command {other}").into()),
    }
    Ok(())
}
