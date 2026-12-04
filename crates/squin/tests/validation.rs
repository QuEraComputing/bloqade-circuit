mod common;

use kirin::prelude::*;
use squin::{Rule, Violation};

fn program(body: &str) -> String {
    format!(
        "stage @kernel fn @main() -> Int;
         specialize @kernel fn @main() -> Int digraph ^main() {{ {body} }}"
    )
}

fn violations(body: &str) -> Vec<Violation> {
    match common::check(&program(body)) {
        Err(common::Rejected::Invalid(found)) => found,
        Err(error) => panic!("the kernel must parse: {error:?}"),
        Ok(_) => panic!("the verifier must reject the kernel"),
    }
}

fn rejects(body: &str) {
    violations(body);
}

#[test]
fn a_value_cannot_cross_between_if_arms() {
    let found = common::check(&program(
        "%c = constant false -> Bool;
         %v = if %c () then digraph ^then() {
           %x = constant 7 -> Int;
           yield %x;
         } else digraph ^else() { yield %x; } -> Int;
         yield %v;",
    ));
    // The read names no value in its scope, so the parser rejects the text before the verifier runs.
    assert!(
        matches!(found, Err(common::Rejected::Parse(_))),
        "the parser must reject the kernel"
    );
}

#[test]
fn a_value_cannot_escape_a_loop_body() {
    let found = common::check(&program(
        "%z = constant 0 -> Int;
         %o = constant 1 -> Int;
         for %z..%z step %o () do digraph ^body(%k: Int) {
           %x = constant 7 -> Int;
           yield;
         };
         yield %x;",
    ));
    // The read names no value in its scope, so the parser rejects the text before the verifier runs.
    assert!(
        matches!(found, Err(common::Rejected::Parse(_))),
        "the parser must reject the kernel"
    );
}

#[test]
fn a_loop_body_requires_an_integer_index() {
    for arguments in ["", "%k: Float", "%k: Bool"] {
        rejects(&format!(
            "%z = constant 0 -> Int;
             %o = constant 1 -> Int;
             for %z..%o step %o () do digraph ^body({arguments}) {{ yield; }};
             yield %z;"
        ));
    }
}

#[test]
fn a_loop_cannot_take_a_wire_as_a_bound() {
    rejects(
        "%z = constant 0 -> Int;
         %o = constant 1 -> Int;
         %a = alloc;
         for %a..%o step %o () do digraph ^body(%k: Int) { yield; };
         yield %z;",
    );
}

#[test]
fn if_arms_must_take_every_input() {
    let found = violations(
        "%c = constant true -> Bool;
         %n = constant 0 -> Int;
         %x = if %c (%n) then digraph ^then(%p: Int) { yield %p; }
         else digraph ^else() { %m = constant 1 -> Int; yield %m; } -> Int;
         yield %x;",
    );
    assert!(
        matches!(found.as_slice(), [Violation::Arity { .. }]),
        "{found:?}"
    );
}

#[test]
fn outer_values_enter_nested_graphs_as_inputs() {
    let text = program(
        "%n = constant 0 -> Int;
         %o = constant 1 -> Int;
         %c = constant true -> Bool;
         %answer = for %n..%o step %o (%n, %c, %o) do digraph ^body(%k: Int, %sum: Int) capture(%flag: Bool, %one: Int) {
           %next = if %flag (%sum, %one, %k) then digraph ^then() capture(%s: Int, %p: Int, %i: Int) {
             %v = add %s, %p -> Int;
             yield %v;
           } else digraph ^else() capture(%s: Int, %p: Int, %i: Int) { yield %i; } -> Int;
           yield %next;
         } -> Int;
         yield %answer;",
    );
    assert!(common::check(&text).is_ok(), "{text}");
}

#[test]
fn a_borrow_count_cannot_overflow() {
    let text = "stage @kernel fn @main(Tensor[Wire; ?; lent=4294967295]) -> Tensor[Wire; ?];
                specialize @kernel fn @main(Tensor[Wire; ?; lent=4294967295]) -> Tensor[Wire; ?] digraph ^main(%r: Tensor[Wire; ?; lent=4294967295]) {
                  %i = constant 0 -> Int;
                  %r1, %s, %a = borrow %r, %i -> Tensor[Wire; ?];
                  free %a;
                  yield %r1;
                }";
    let Err(common::Rejected::Invalid(errors)) = common::check(text) else {
        panic!("The verifier must reject the borrow count.");
    };
    assert!(errors.iter().any(|error| error.rule() == Rule::Type));
}

#[test]
fn a_register_cannot_have_more_open_borrows_than_elements() {
    let text = "stage @kernel fn @main(Tensor[Wire; 2; lent=3]) -> Tensor[Wire; 2; lent=3];
                specialize @kernel fn @main(Tensor[Wire; 2; lent=3]) -> Tensor[Wire; 2; lent=3] digraph ^main(%r: Tensor[Wire; 2; lent=3]) {
                  yield %r;
                }";
    assert!(matches!(
        common::check(text),
        Err(common::Rejected::Invalid(_))
    ));
}

#[test]
fn float_literals_must_stay_finite() {
    for value in ["1.0e309", "-1.0e309"] {
        let text = program(&format!(
            "%x = constant {value} -> Float; %n = constant 0 -> Int; yield %n;"
        ));
        assert!(matches!(
            common::check(&text),
            Err(common::Rejected::Parse(_))
        ));
    }
    let kernel = common::check(&program(
        "%x = constant 1.0e308 -> Float; %n = constant 0 -> Int; yield %n;",
    ))
    .unwrap();
    assert!(common::check(&kernel.sprint()).is_ok());
}
