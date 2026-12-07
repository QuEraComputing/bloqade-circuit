//! Check the extra wire inputs of `tensor.update`, which let a body use an outside wire.

mod common;

use kirin::prelude::*;
use squin::Rule;

/// Copy the bit of cell 1 of a register onto an ancilla through a one-cell update.
const ANCILLA: &str = "
    %n = constant 3 -> Int;
    %one = constant 1 -> Int;
    %zero = constant 0 -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %anc = alloc;
    %r1, %anc1 = tensor.update %r0 [(%one)] (%anc) do digraph ^b(%q: Wire, %a: Wire) {
      %q1 = x %q;
      %q2, %a1 = cx %q1, %a;
      yield %q2, %a1;
    } -> Tensor[Wire; 3], Wire;
    %anc2, %m = measure %anc1;
    free %anc2;
    %r2, %bits = measure_register %r1 -> Tensor[Wire; 3], Tensor[MeasurementResult; 3];
    free_register %r2;
    yield %zero;";

/// Return the kernel text of `body` with a `@kernel` stage, as `common::check` reads it.
fn text(body: &str) -> String {
    let signature = "fn @main() -> Int";
    format!(
        "stage @kernel {signature};\nspecialize @kernel {signature} digraph ^main() {{\n{body}\n}}\n"
    )
}

#[test]
fn the_extra_inputs_print_and_parse_again() {
    let program = common::check(&text(ANCILLA)).unwrap();
    let printed = program.sprint();
    assert!(printed.contains("[(%one)] (%anc) do digraph"), "{printed}");
    assert!(printed.contains("-> Tensor[Wire; 3], Wire;"), "{printed}");
    assert_eq!(common::check(&printed).unwrap().sprint(), printed);
}

#[test]
fn the_body_acts_on_the_cell_and_the_ancilla() {
    let program = common::check(&text(ANCILLA)).unwrap();
    let expected = "x 1\ncnot 1 3\nmeasure 3\nmeasure 0\nmeasure 1\nmeasure 2\n";
    assert_eq!(common::gates(&program), expected);
}

#[test]
fn a_yield_can_move_the_ancilla_into_the_cell() {
    let moved = ANCILLA
        .replace("yield %q2, %a1;", "yield %a1, %q2;")
        .replace(
            "%anc2, %m = measure %anc1;",
            "%anc2 = h %anc1;\n%anc3, %m = measure %anc2;",
        )
        .replace("free %anc2;", "free %anc3;");
    let program = common::check(&text(&moved)).unwrap();
    let expected = "x 1\ncnot 1 3\nh 1\nmeasure 1\nmeasure 0\nmeasure 3\nmeasure 2\n";
    assert_eq!(common::gates(&program), expected);
}

#[test]
fn the_verifier_checks_the_extra_ports_yields_and_results() {
    for (from, to, rule) in [
        ("yield %q2, %a1;", "yield %q2;", Rule::Type),
        ("%a: Wire", "%a: Bool", Rule::Type),
        (
            "-> Tensor[Wire; 3], Wire;",
            "-> Tensor[Wire; 3], Bool;",
            Rule::Type,
        ),
        ("(%anc) do", "(%anc, %anc) do", Rule::SingleUse),
    ] {
        let Err(common::Rejected::Invalid(issues)) =
            common::check(&text(&ANCILLA.replace(from, to)))
        else {
            panic!("The verifier must reject the update after {to}.");
        };
        assert!(
            issues.iter().any(|issue| issue.rule() == rule),
            "{to}: {issues:?}"
        );
    }
}

#[test]
fn the_update_threads_the_tensor_and_each_extra_wire() {
    use squin::Threads;
    use squin::ir::dialects::tensor::TensorOp;
    let program = common::check(&text(ANCILLA)).unwrap();
    let stage = program
        .stage(program.stage_by_name("kernel").unwrap())
        .and_then(squin::SquinStage::squin)
        .unwrap();
    let addresses = squin::analysis::address::analyze(&program, "kernel", "main").unwrap();
    let body = squin::ir::query::kernel_graph(stage, addresses.definition()).unwrap();
    let update = squin::ir::query::graph_order(stage, body)
        .unwrap()
        .into_iter()
        .find_map(|node| match node.definition(stage) {
            squin::Squin::Tensor(TensorOp::Update(update)) => Some(update.clone()),
            _ => None,
        })
        .expect("the kernel holds one update");
    let pairs = update.threads();
    assert_eq!(pairs.len(), 2);
    assert_eq!(pairs[1], (update.inputs[0], update.outputs[0]));
}

#[test]
fn both_dot_views_draw_the_ancilla() {
    use squin::emit::dot::{View, emit};
    let program = common::check(&text(ANCILLA)).unwrap();
    for view in [View::Simple, View::Full] {
        let dot = emit(&program, "kernel", "main", view).unwrap();
        assert!(dot.contains("cx"), "{dot}");
    }
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_copies_the_cell_onto_the_ancilla() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    let program = common::check(&text(ANCILLA)).unwrap();
    assert_eq!(common::ppvm::run(&program), [One, Zero, One, Zero]);
}
