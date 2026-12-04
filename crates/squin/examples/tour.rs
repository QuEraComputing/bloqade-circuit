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

const RESET: &str = "\x1b[0m";

fn paint(code: &str, text: &str) -> String {
    format!("\x1b[{code}m{text}{RESET}")
}

fn header(title: &str) {
    println!("\n{}\n", paint("1;38;5;117", &format!("== {title} ==")));
}

/// Color one token of Kirin text by its class.
fn kirin_word(word: &str) -> String {
    const STRUCTURE: [&str; 7] = [
        "stage",
        "specialize",
        "fn",
        "digraph",
        "capture",
        "call.named",
        "call",
    ];
    const CONTROL: [&str; 8] = ["if", "for", "while", "step", "then", "else", "do", "yield"];
    const GATES: [&str; 19] = [
        "x",
        "y",
        "z",
        "h",
        "s",
        "s_dag",
        "t",
        "t_dag",
        "sqrt_x",
        "sqrt_x_dag",
        "sqrt_y",
        "sqrt_y_dag",
        "rx",
        "ry",
        "rz",
        "u3",
        "cx",
        "cy",
        "cz",
    ];
    const QUANTUM: [&str; 25] = [
        "alloc",
        "free",
        "measure",
        "reset",
        "alloc_register",
        "free_register",
        "measure_register",
        "borrow",
        "release",
        "is_zero",
        "is_one",
        "is_lost",
        "depolarize",
        "depolarize2",
        "pauli_channel",
        "qubit_loss",
        "pauli_channel2",
        "qubit_leakage",
        "correlated_loss",
        "tensor.new",
        "tensor.get",
        "tensor.set",
        "tensor.len",
        "tensor.offset",
        "tensor.update",
    ];
    let first = word.chars().next().unwrap_or(' ');
    let code = match first {
        '%' => "38;5;81",
        '^' => "38;5;176",
        '@' => "1;38;5;221",
        '0'..='9' | '-' if word.chars().any(|c| c.is_ascii_digit()) => "38;5;209",
        _ if STRUCTURE.contains(&word) => "38;5;75",
        _ if CONTROL.contains(&word) => "1;38;5;176",
        _ if GATES.contains(&word) => "1;38;5;114",
        _ if QUANTUM.contains(&word) => "38;5;114",
        _ if first.is_ascii_uppercase() || ["i64", "f64", "bool"].contains(&word) => "38;5;221",
        _ if word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => "38;5;75",
        _ => "",
    };
    if code.is_empty() {
        word.to_string()
    } else {
        paint(code, word)
    }
}

/// Split `line` into words and punctuation, and color each word with `color`.
fn tokens(line: &str, color: fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if !word.is_empty() {
            out.push_str(&color(word));
            word.clear();
        }
    };
    for c in line.chars() {
        if c.is_alphanumeric() || "_%^@.:".contains(c) || (c == '-' && word.is_empty()) {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push_str(&paint("38;5;246", &c.to_string()));
        }
    }
    flush(&mut word, &mut out);
    out
}

/// Print Kirin text with each token colored.
fn show_kirin(text: &str) {
    for line in text.lines() {
        match line.find("//") {
            Some(start) => println!(
                "{}{}",
                tokens(&line[..start], kirin_word),
                paint("3;38;5;244", &line[start..])
            ),
            None => println!("{}", tokens(line, kirin_word)),
        }
    }
}

/// Color one token of Python squin text by its class.
fn python_word(word: &str) -> String {
    const KEYWORDS: [&str; 14] = [
        "def", "return", "if", "else", "for", "in", "while", "break", "import", "from", "True",
        "False", "range", "not",
    ];
    if let Some(name) = word.strip_prefix("squin.") {
        return format!(
            "{}{}",
            paint("38;5;246", "squin."),
            paint("1;38;5;114", name)
        );
    }
    match word.chars().next().unwrap_or(' ') {
        '@' => paint("1;38;5;221", word),
        '0'..='9' => paint("38;5;209", word),
        _ if KEYWORDS.contains(&word) => paint("1;38;5;176", word),
        _ if ["bloqade", "squin", "math"].contains(&word) || word.starts_with("math.") => {
            paint("38;5;75", word)
        }
        _ => paint("38;5;81", word),
    }
}

/// Print Python squin text with each token colored.
fn show_python(text: &str) {
    for line in text.lines() {
        match line.find('#') {
            Some(start) => println!(
                "{}{}",
                tokens(&line[..start], python_word),
                paint("3;38;5;244", &line[start..])
            ),
            None => println!("{}", tokens(line, python_word)),
        }
    }
}

/// Color one token of ppvm `.sst` text by its class.
fn sst_word(word: &str) -> String {
    if let Some(name) = word.strip_prefix("circuit::circuit.") {
        return format!(
            "{}{}",
            paint("38;5;246", "circuit::circuit."),
            paint("1;38;5;114", name)
        );
    }
    if let Some(name) = word.strip_prefix("cpu::cpu.") {
        return format!(
            "{}{}",
            paint("38;5;246", "cpu::cpu."),
            paint("38;5;75", name)
        );
    }
    match word.chars().next().unwrap_or(' ') {
        '@' => paint("38;5;176", word),
        '0'..='9' | '-' => paint("38;5;209", word),
        _ if word == "device" || word == "fn" => paint("1;38;5;221", word),
        _ if ["i64", "f64", "bool", "u32", "u64", "heap_ref"].contains(&word) => {
            paint("38;5;221", word)
        }
        _ => word.to_string(),
    }
}

/// Print ppvm text with each token colored and the slot placeholders folded into one line.
fn show_sst(text: &str) {
    let placeholder = "cpu::cpu.const bool, false";
    let reserved = text
        .lines()
        .filter(|line| line.trim() == placeholder)
        .count();
    let mut folded = false;
    for line in text.lines() {
        if line.trim() == placeholder {
            if !folded {
                let note = format!("    // ... {reserved} slot placeholders: `{placeholder}`");
                println!("{}", paint("3;38;5;244", &note));
                folded = true;
            }
            continue;
        }
        match line.find("//") {
            Some(start) => println!(
                "{}{}",
                tokens(&line[..start], sst_word),
                paint("3;38;5;244", &line[start..])
            ),
            None => println!("{}", tokens(line, sst_word)),
        }
    }
}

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
        return Err("usage: tour kernel|verify|optimize|emit FILE [OUT]".into());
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
