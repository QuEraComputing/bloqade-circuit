//! Draw a `.kirin` kernel as a Graphviz picture.
//!
//! The example prints the Graphviz text of the function `@main`. With
//! `--full`, the picture shows every statement, port and yield. Pipe the text
//! into the `dot` program of Graphviz to get an SVG file:
//! `cargo run -q -p squin --example dot -- crates/squin/examples/grover.kirin | nix shell nixpkgs#graphviz -c dot -Tsvg -o grover.svg`.

use kirin::prelude::*;
use squin::Program;
use squin::emit::dot::View;

const USAGE: &str = "usage: dot FILE [--full]";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let file = arguments.next().ok_or(USAGE)?;
    let view = match arguments.next().as_deref() {
        None => View::Simple,
        Some("--full") => View::Full,
        Some(_) => return Err(USAGE.into()),
    };
    let mut program = Program::new();
    program.parse(&std::fs::read_to_string(&file)?)?;
    print!(
        "{}",
        squin::emit::dot::emit(&program, "kernel", "main", view)?
    );
    Ok(())
}
