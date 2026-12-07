//! Add depolarizing noise to the Grover search of `grover.kirin` and print how often ppvm still finds the item 101.
//!
//! For each noise probability `p`, the `add_noise` pass puts `depolarize(p)`
//! on each qubit after every gate. The search has no two-qubit gate, so the
//! two-qubit probability plays no part. Run
//! `cargo run --release -p squin --features ppvm --example noisy_grover -- 1000`
//! for 1000 shots at each `p`. Without the `ppvm` feature, the example
//! prints the noisy ppvm text for `p = 0.01`.

use kirin::prelude::*;
use squin::Program;
use squin::rewrite::passes::{NoiseModel, add_noise};

/// Parse the Grover kernel and add depolarizing noise with probability `p` after each gate.
fn noisy(p: f64) -> Result<Program, Box<dyn std::error::Error>> {
    let mut program = Program::new();
    program.parse(include_str!("grover.kirin"))?;
    let stage = program.stage_by_name("kernel").ok_or("no @kernel stage")?;
    let model = NoiseModel {
        one_qubit: p,
        two_qubit: p,
    };
    add_noise(&mut program, stage, model)?;
    Ok(program)
}

#[cfg(feature = "ppvm")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let shots: usize = std::env::args().nth(1).map_or(Ok(1000), |n| n.parse())?;
    let path = std::env::temp_dir().join(format!("noisy-grover-{}.ssb", std::process::id()));
    let path_text = path
        .to_str()
        .ok_or("temporary path is not UTF-8")?
        .to_string();
    println!("p       P(101)");
    for p in [0.0, 0.001, 0.003, 0.01, 0.03, 0.1] {
        std::fs::write(
            &path,
            squin::emit::ppvm::bytecode(&noisy(p)?, "kernel", "main")?,
        )?;
        let mut found = 0;
        for _ in 0..shots {
            let mut machine = ppvm_vihaco::composite::PPVM::default();
            machine.load_bytecode_file(&path_text)?;
            machine.run()?;
            let bits: Vec<bool> = machine
                .measurement_record()
                .into_iter()
                .flatten()
                .map(|outcome| outcome == One)
                .collect();
            if bits == [true, false, true] {
                found += 1;
            }
        }
        println!("{p:<7} {:.3}", found as f64 / shots as f64);
    }
    std::fs::remove_file(&path)?;
    Ok(())
}

#[cfg(not(feature = "ppvm"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!(
        "{}",
        squin::emit::ppvm::emit(&noisy(0.01)?, "kernel", "main")?
    );
    Ok(())
}
