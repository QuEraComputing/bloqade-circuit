//! Print Kirin text with each token colored by its class.

use super::paint::{paint, tokens};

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

/// Print Kirin text with each token colored.
pub(super) fn show_kirin(text: &str) {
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
