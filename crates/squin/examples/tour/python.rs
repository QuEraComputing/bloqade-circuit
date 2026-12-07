//! Print Python squin text with each token colored by its class.

use super::paint::{paint, tokens};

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
pub(super) fn show_python(text: &str) {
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
