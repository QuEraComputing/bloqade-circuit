//! Write a `.kirin` kernel as ppvm text, or run it on ppvm and count the outcomes.
//!
//! `cargo run -p squin --example ppvm -- crates/squin/examples/bell.kirin` prints the
//! ppvm `.sst` text of the function `@main`. With the `ppvm` feature and a
//! shot count, the example runs the kernel and prints how often each
//! measurement record appears:
//! `cargo run -p squin --features ppvm --example ppvm -- crates/squin/examples/grover.kirin 1000`.

use kirin::prelude::*;
use squin::Program;

const USAGE: &str = "usage: ppvm FILE [SHOTS]";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let file = arguments.next().ok_or(USAGE)?;
    let mut program = Program::new();
    program.parse(&std::fs::read_to_string(&file)?)?;
    match arguments.next() {
        None => print!("{}", squin::emit::ppvm::emit(&program, "kernel", "main")?),
        Some(shots) => run(&program, shots.parse()?)?,
    }
    Ok(())
}

/// Run the kernel `shots` times and print each measurement record with its count, such as `00  507`.
#[cfg(feature = "ppvm")]
fn run(program: &Program, shots: usize) -> Result<(), Box<dyn std::error::Error>> {
    use ppvm_vihaco::measurements::MeasurementOutcome;
    let path = std::env::temp_dir().join(format!("squin-{}.ssb", std::process::id()));
    std::fs::write(
        &path,
        squin::emit::ppvm::bytecode(program, "kernel", "main")?,
    )?;
    let path_text = path.to_str().ok_or("The temporary path is not UTF-8.")?;
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..shots {
        let mut machine = ppvm_vihaco::composite::PPVM::default();
        machine.load_bytecode_file(path_text)?;
        machine.run()?;
        let record = machine.measurement_record().into_iter().flatten();
        let bits = record.map(|outcome| match outcome {
            MeasurementOutcome::One => '1',
            MeasurementOutcome::Lost => 'L',
            _ => '0',
        });
        *counts.entry(bits.collect()).or_default() += 1;
    }
    std::fs::remove_file(&path)?;
    for (bits, count) in counts {
        println!("{bits}  {count:>5}");
    }
    Ok(())
}

/// Stop with an error, because a run needs the `ppvm` feature.
#[cfg(not(feature = "ppvm"))]
fn run(_program: &Program, _shots: usize) -> Result<(), Box<dyn std::error::Error>> {
    Err("A run needs the ppvm feature: add `--features ppvm`.".into())
}
