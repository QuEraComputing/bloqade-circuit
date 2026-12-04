//! Verify the kernel `@main` of a `.kirin` file and write it as ppvm text, a Graphviz picture, or both.
//!
//! ```text
//! emit FILE [--sst OUT.sst] [--svg OUT.svg] [--full] [--inline]
//! ```
//!
//! `--sst` writes ppvm `.sst` text. `--svg` draws the kernel with the `dot`
//! program of Graphviz, which must be on the PATH, for example through
//! `nix shell nixpkgs#graphviz`. `--full` draws every statement and port, and
//! `--inline` replaces each call by the graph of its callee first. Without
//! `--sst` and `--svg`, the example prints the ppvm text.

use std::error::Error;
use std::io::Write;
use std::process::{Command, Stdio};

use kirin::prelude::*;
use squin::emit::dot::View;
use squin::{Program, SquinStage, verify};

const USAGE: &str = "usage: emit FILE [--sst OUT.sst] [--svg OUT.svg] [--full] [--inline]";

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let file = arguments.next().ok_or(USAGE)?;
    let (mut sst, mut svg, mut view, mut inlined) = (None, None, View::Simple, false);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--sst" => sst = Some(arguments.next().ok_or(USAGE)?),
            "--svg" => svg = Some(arguments.next().ok_or(USAGE)?),
            "--full" => view = View::Full,
            "--inline" => inlined = true,
            _ => return Err(USAGE.into()),
        }
    }
    let mut program = Program::new();
    program
        .parse(&std::fs::read_to_string(&file)?)
        .map_err(|error| format!("{file}: {error:?}"))?;
    let stage = program
        .stage_by_name("kernel")
        .ok_or("The file has no @kernel stage.")?;
    if let Err(violations) = verify(program.stage(stage).and_then(SquinStage::squin).unwrap()) {
        let lines: Vec<String> = violations.iter().map(ToString::to_string).collect();
        return Err(lines.join("\n").into());
    }
    if inlined {
        squin::rewrite::inline::inline(&mut program, "kernel")?;
    }
    if let Some(path) = &svg {
        let picture = squin::emit::dot::emit(&program, "kernel", "main", view)?;
        std::fs::write(path, render(&picture)?)?;
        println!("wrote {path}");
    }
    match &sst {
        Some(path) => {
            std::fs::write(path, squin::emit::ppvm::emit(&program, "kernel", "main")?)?;
            println!("wrote {path}");
        }
        None if svg.is_none() => print!("{}", squin::emit::ppvm::emit(&program, "kernel", "main")?),
        None => {}
    }
    Ok(())
}

/// Return the SVG picture that Graphviz draws from the Graphviz text `picture`.
fn render(picture: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut dot = Command::new("dot")
        .arg("-Tsvg")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("Graphviz `dot` did not start ({error}). Run the example inside `nix shell nixpkgs#graphviz`."))?;
    dot.stdin
        .take()
        .ok_or("dot has no input")?
        .write_all(picture.as_bytes())?;
    let output = dot.wait_with_output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    Ok(output.stdout)
}
