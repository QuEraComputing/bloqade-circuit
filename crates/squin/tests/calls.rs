//! Check kernels that return several values, calls between kernels, and the inline pass.

mod common;

use kirin::prelude::*;
use squin::emit::dot::{View, emit as dot};
use squin::rewrite::inline::{InlineError, inline};
use squin::{Program, Rule, SquinStage, Violation, verify};

const CALLS: &str = include_str!("kernels/calls.kirin");

fn parse(text: &str) -> Program {
    let mut program = Program::new();
    program.parse(text).expect("the program parses");
    program
}

/// Return every violation of `verify` and `verify::calls` for the stage `@kernel` of `text`.
fn violations(text: &str) -> Vec<Violation> {
    let program = parse(text);
    let id = program.stage_by_name("kernel").unwrap();
    let local = verify(program.stage(id).and_then(SquinStage::squin).unwrap());
    let calls = squin::verify::calls(&program, "kernel");
    [local, calls]
        .into_iter()
        .flat_map(|result| result.err().unwrap_or_default())
        .collect()
}

/// Wrap `body` in a program with the kernel `@flip(Qubit) -> Qubit` and a kernel `@main`.
fn with_flip(body: &str) -> String {
    format!(
        "stage @kernel fn @flip(Qubit) -> Qubit;
         stage @kernel fn @main() -> Int;
         specialize @kernel fn @flip(Qubit) -> Qubit digraph ^flip(%q: Qubit) {{
           %q1 = x %q;
           yield %q1;
         }}
         specialize @kernel fn @main() -> Int digraph ^main() {{
           {body}
         }}"
    )
}

#[test]
fn a_program_with_calls_verifies_and_prints_the_same_text_again() {
    assert_eq!(violations(CALLS), []);
    let program = parse(CALLS);
    let text = program.sprint();
    assert!(text.contains("-> (Qubit, Bool)"), "{text}");
    assert_eq!(parse(&text).sprint(), text);
}

#[test]
fn a_call_of_an_unknown_kernel_fails() {
    let body = "%q0 = alloc; %q1 = call.named @missing(%q0) -> Qubit; free %q1; %n = constant 0 -> Int; yield %n;";
    let found = violations(&with_flip(body));
    assert!(
        matches!(found.as_slice(), [Violation::UnknownCallee { callee }] if callee == "@missing"),
        "{found:?}"
    );
}

#[test]
fn a_call_with_the_wrong_argument_type_or_result_count_fails() {
    let body = "%f = constant 1.0 -> Float; %q1 = call.named @flip(%f) -> Qubit; free %q1; %n = constant 0 -> Int; yield %n;";
    let found: Vec<Rule> = violations(&with_flip(body))
        .iter()
        .map(Violation::rule)
        .collect();
    assert_eq!(found, [Rule::Type], "{found:?}");
    let body = "%q0 = alloc; %q1, %q2 = call.named @flip(%q0) -> Qubit, Qubit; free %q1; free %q2; %n = constant 0 -> Int; yield %n;";
    let found = violations(&with_flip(body));
    assert!(
        found.iter().any(|v| matches!(
            v,
            Violation::Arity {
                expected: 1,
                found: 2,
                ..
            }
        )),
        "{found:?}"
    );
    let named =
        |v: &Violation| matches!(v, Violation::Arity { .. }) && v.to_string().contains("%q1");
    assert!(found.iter().any(named), "{found:?}");
}

#[test]
fn a_kernel_that_calls_itself_fails_and_does_not_inline() {
    let text = "stage @kernel fn @f(Qubit) -> Qubit;
                specialize @kernel fn @f(Qubit) -> Qubit digraph ^f(%q: Qubit) {
                  %q1 = call.named @f(%q) -> Qubit;
                  yield %q1;
                }";
    let found = violations(text);
    assert!(
        matches!(found.as_slice(), [Violation::Recursion { function }] if function == "@f"),
        "{found:?}"
    );
    let mut program = parse(text);
    let before = program.sprint();
    assert!(matches!(
        inline(&mut program, "kernel"),
        Err(InlineError::Recursion(_))
    ));
    assert_eq!(program.sprint(), before);
}

#[test]
fn a_kernel_must_yield_one_value_for_each_element_of_its_tuple() {
    let text = "stage @kernel fn @two(Qubit) -> (Qubit, Int);
                specialize @kernel fn @two(Qubit) -> (Qubit, Int) digraph ^two(%q: Qubit) {
                  yield %q;
                }";
    let found = violations(text);
    assert!(
        found.iter().any(|v| matches!(
            v,
            Violation::Arity {
                expected: 2,
                found: 1,
                ..
            }
        )),
        "{found:?}"
    );
}

#[test]
fn no_value_has_a_tuple_type() {
    let body = "%t = constant 1 -> (Int, Int); %n = constant 0 -> Int; yield %n;";
    let found: Vec<Rule> = violations(&with_flip(body))
        .iter()
        .map(Violation::rule)
        .collect();
    assert!(found.contains(&Rule::Type), "{found:?}");
}

#[test]
fn the_inline_pass_gives_each_call_its_own_qubits() {
    let mut program = parse(CALLS);
    assert!(squin::emit::ppvm::emit(&program, "kernel", "main").is_err());
    assert_eq!(inline(&mut program, "kernel").unwrap(), 2);
    let text = program.sprint();
    let main = &text[text.find("fn @main ()").unwrap()..];
    assert!(!main.contains("call."), "{main}");
    assert_eq!(main.matches(" = alloc;").count(), 3, "{main}");
    assert_eq!(violations(&text), []);
    let ppvm = squin::emit::ppvm::emit(&program, "kernel", "main").unwrap();
    assert_eq!(
        ppvm.matches("circuit::circuit.measure").count(),
        2,
        "{ppvm}"
    );
}

#[test]
fn the_picture_draws_each_call_as_one_node() {
    let program = parse(CALLS);
    let text = dot(&program, "kernel", "main", View::Simple).unwrap();
    assert_eq!(text.matches("label=\"call @prepare\"").count(), 2, "{text}");
}
