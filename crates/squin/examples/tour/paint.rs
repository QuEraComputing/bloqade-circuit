//! Color terminal text with ANSI escape codes.

/// Reset the color of the terminal.
const RESET: &str = "\x1b[0m";

/// Wrap `text` in the ANSI color code `code`, such as `1;38;5;117`.
pub(super) fn paint(code: &str, text: &str) -> String {
    format!("\x1b[{code}m{text}{RESET}")
}

/// Print `title` as a colored section header.
pub(super) fn header(title: &str) {
    println!("\n{}\n", paint("1;38;5;117", &format!("== {title} ==")));
}

/// Split `line` into words and punctuation, and color each word with `color`.
pub(super) fn tokens(line: &str, color: fn(&str) -> String) -> String {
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
