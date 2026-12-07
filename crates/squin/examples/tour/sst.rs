//! Print ppvm `.sst` text with each token colored by its class.

use super::paint::{paint, tokens};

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
pub(super) fn show_sst(text: &str) {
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
