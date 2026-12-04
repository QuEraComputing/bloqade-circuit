//! Run a three-qubit Grover search for the item 101 on ppvm and print how often each outcome appears.
//!
//! Two Grover iterations on eight items find the marked item with
//! probability sin(5 asin(1 / sqrt 8)) squared, about 0.945. Run
//! `cargo run -p squin --features ppvm --example grover -- 2000` for 2000
//! shots. Without the `ppvm` feature, the example prints the ppvm text.

use kirin::prelude::*;
use squin::{Program, SquinStage, verify};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut program = Program::new();
    program.parse(include_str!("grover.kirin"))?;
    let stage = program.stage_by_name("kernel").ok_or("no @kernel stage")?;
    if let Err(violations) = verify(program.stage(stage).and_then(SquinStage::squin).unwrap()) {
        return Err(format!("{violations:?}").into());
    }
    let shots: usize = std::env::args().nth(1).map_or(Ok(2000), |n| n.parse())?;
    run(&program, shots)
}

#[cfg(feature = "ppvm")]
fn run(program: &Program, shots: usize) -> Result<(), Box<dyn std::error::Error>> {
    use ppvm_vihaco::measurements::MeasurementOutcome;
    let bytes = squin::emit::ppvm::bytecode(program, "kernel", "main")?;
    let path = std::env::temp_dir().join(format!("grover-{}.ssb", std::process::id()));
    std::fs::write(&path, &bytes)?;
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..shots {
        let mut machine = ppvm_vihaco::composite::PPVM::default();
        machine.load_bytecode_file(path.to_str().ok_or("temporary path is not UTF-8")?)?;
        machine.run()?;
        let outcomes = machine.measurement_record().into_iter().flatten();
        let bits = outcomes.map(|outcome| match outcome {
            MeasurementOutcome::One => '1',
            _ => '0',
        });
        *counts.entry(bits.collect()).or_default() += 1;
    }
    std::fs::remove_file(&path)?;
    for (bits, count) in counts {
        println!("{bits}  {count:>5}  {:.3}", count as f64 / shots as f64);
    }
    Ok(())
}

#[cfg(not(feature = "ppvm"))]
fn run(program: &Program, _shots: usize) -> Result<(), Box<dyn std::error::Error>> {
    print!("{}", squin::emit::ppvm::emit(program, "kernel", "main")?);
    Ok(())
}
