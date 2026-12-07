//! Check a `tensor.update` that selects cells from two tensors at once.

mod common;

use kirin::prelude::*;
use squin::Rule;

/// Flip cell 1 of a data register and copy it onto cell 0 of an ancilla register with one update.
const COPY: &str = "
    %two = constant 2 -> Int;
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %d0 = alloc_register %two -> Tensor[Wire; 2];
    %a0 = alloc_register %two -> Tensor[Wire; 2];
    %d1, %a1 = tensor.update %d0 [(%one)], %a0 [(%zero)] do digraph ^copy(%x: Wire, %y: Wire) {
      %x1 = x %x;
      %x2, %y1 = cx %x1, %y;
      yield %x2, %y1;
    } -> Tensor[Wire; 2], Tensor[Wire; 2];
    %d2, %dbits = measure_register %d1 -> Tensor[Wire; 2], Tensor[MeasurementResult; 2];
    %a2, %abits = measure_register %a1 -> Tensor[Wire; 2], Tensor[MeasurementResult; 2];
    free_register %d2;
    free_register %a2;
    yield %zero;";

/// Return the kernel text of `body` with a `@kernel` stage, as `common::check` reads it.
fn text(body: &str) -> String {
    let signature = "fn @main() -> Int";
    format!(
        "stage @kernel {signature};\nspecialize @kernel {signature} digraph ^main() {{\n{body}\n}}\n"
    )
}

/// Return `COPY` with an extra ancilla wire that the body also entangles.
fn with_extra() -> String {
    COPY.replace(
        "%d1, %a1 = tensor.update %d0 [(%one)], %a0 [(%zero)] do digraph ^copy(%x: Wire, %y: Wire) {",
        "%w = alloc;\n%d1, %a1, %w1 = tensor.update %d0 [(%one)], %a0 [(%zero)] (%w) do digraph ^copy(%x: Wire, %y: Wire, %z: Wire) {",
    )
    .replace("yield %x2, %y1;", "%y2, %z1 = cx %y1, %z;\nyield %x2, %y2, %z1;")
    .replace(
        "} -> Tensor[Wire; 2], Tensor[Wire; 2];",
        "} -> Tensor[Wire; 2], Tensor[Wire; 2], Wire;\nfree %w1;",
    )
}

#[test]
fn two_tensors_print_and_parse_again() {
    for body in [COPY.to_string(), with_extra()] {
        let program = common::check(&text(&body)).unwrap();
        let printed = program.sprint();
        assert!(
            printed.contains("tensor.update %d0 [(%one)], %a0 [(%zero)]"),
            "{printed}"
        );
        assert_eq!(common::check(&printed).unwrap().sprint(), printed);
    }
    let printed = common::check(&text(&with_extra())).unwrap().sprint();
    assert!(printed.contains("[(%zero)] (%w) do digraph"), "{printed}");
    assert!(
        printed.contains("} -> Tensor[Wire; 2], Tensor[Wire; 2], Wire;"),
        "{printed}"
    );
}

#[test]
fn the_body_gets_the_cells_of_each_tensor_in_order() {
    let program = common::check(&text(COPY)).unwrap();
    let expected = "x 1\ncnot 1 2\nmeasure 0\nmeasure 1\nmeasure 2\nmeasure 3\n";
    assert_eq!(common::gates(&program), expected);
}

#[test]
fn the_verifier_rejects_a_repeated_tensor_a_wrong_port_count_and_mixed_shapes() {
    let twice = COPY.replace("%a0 [(%zero)] do", "%d0 [(%zero)] do");
    let ports = COPY
        .replace("(%x: Wire, %y: Wire)", "(%x: Wire, %y: Wire, %z: Wire)")
        .replace("%x1 = x %x;", "%x1 = x %x;\nfree %z;");
    let shapes = COPY.replace(
        "} -> Tensor[Wire; 2], Tensor[Wire; 2];",
        "} -> Tensor[Wire; 2], Tensor[Wire; 3];",
    );
    for (body, expected) in [
        (twice, Some("distinct tensors")),
        (ports, None),
        (shapes, Some("shape")),
    ] {
        let Err(common::Rejected::Invalid(issues)) = common::check(&text(&body)) else {
            panic!("The verifier must reject the update.\n{body}");
        };
        assert!(issues.iter().any(|i| i.rule() == Rule::Type), "{issues:?}");
        if let Some(expected) = expected {
            let found = issues.iter().any(|i| i.to_string().contains(expected));
            assert!(found, "{expected}: {issues:?}");
        }
    }
}

#[test]
fn ppvm_rejects_two_cells_with_a_run_time_coordinate() {
    let looped = COPY.replace(
        "%d1, %a1 = tensor.update %d0 [(%one)], %a0 [(%zero)] do digraph ^copy(%x: Wire, %y: Wire) {",
        "%d1, %a1 = tensor.update %d0 [(%k)], %a0 [(%zero)] do digraph ^copy(%x: Wire, %y: Wire) {",
    )
    .replace("%one = constant 1 -> Int;", "%c0 = alloc;\n%c1, %m = measure %c0;\nfree %c1;\n%c = is_one %m;\n%k = if %c () then digraph ^t() { %v = constant 1 -> Int; yield %v; } else digraph ^e() { %w = constant 0 -> Int; yield %w; } -> Int;");
    let program = common::check(&text(&looped)).unwrap();
    let error = squin::emit::ppvm::emit(&program, "kernel", "main").unwrap_err();
    assert!(error.to_string().contains("two or more cells"), "{error}");
}

#[test]
fn both_dot_views_draw_one_box_for_both_tensors() {
    use squin::emit::dot::{View, emit};
    let program = common::check(&text(COPY)).unwrap();
    let full = emit(&program, "kernel", "main", View::Full).unwrap();
    assert!(
        full.contains("label=\"tensor.update [(%one)], [(%zero)]\";"),
        "{full}"
    );
    let simple = emit(&program, "kernel", "main", View::Simple).unwrap();
    assert!(simple.contains("[label=\"cx d[1], a[0]\"]"), "{simple}");
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_copies_a_data_cell_onto_an_ancilla_cell() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    let program = common::check(&text(COPY)).unwrap();
    assert_eq!(common::ppvm::run(&program), [Zero, One, One, Zero]);
    let program = common::check(&text(&with_extra())).unwrap();
    assert_eq!(common::ppvm::run(&program), [Zero, One, One, Zero]);
}
