//! Check a `tensor.update` whose coordinates only the run time knows, such as a loop index.

mod common;

/// Flip cell `i` of a 3-qubit register for each `i` in `0..3` through a one-cell update.
const FLIP_ALL: &str = "
    %n = constant 3 -> Int;
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %r2 = for %zero..%n step %one (%r0) do digraph ^body(%i: Int, %r: Tensor[Wire; 3]) {
      %r1 = tensor.update %r [(%i)] do digraph ^flip(%q: Wire) {
        %q1 = x %q;
        yield %q1;
      } -> Tensor[Wire; 3];
      yield %r1;
    } -> Tensor[Wire; 3];
    %r3, %bits = measure_register %r2 -> Tensor[Wire; 3], Tensor[MeasurementResult; 3];
    free_register %r3;
    yield %zero;";

/// Flip cell `(i, 2)` of a two by three grid for each row `i`.
#[cfg(feature = "ppvm")]
const FLIP_COLUMN: &str = "
    %size = constant 6 -> Int;
    %rows = constant 2 -> Int;
    %two = constant 2 -> Int;
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %g0 = alloc_register %size -> Tensor[Wire; 2, 3];
    %g2 = for %zero..%rows step %one (%g0, %two) do digraph ^row(%i: Int, %g: Tensor[Wire; 2, 3]) capture(%c: Int) {
      %g1 = tensor.update %g [(%i, %c)] do digraph ^flip(%q: Wire) {
        %q1 = x %q;
        yield %q1;
      } -> Tensor[Wire; 2, 3];
      yield %g1;
    } -> Tensor[Wire; 2, 3];
    %g3, %bits = measure_register %g2 -> Tensor[Wire; 2, 3], Tensor[MeasurementResult; 2, 3];
    free_register %g3;
    yield %zero;";

/// Return the kernel text of `body` with a `@kernel` stage, as `common::check` reads it.
#[cfg(feature = "ppvm")]
fn text(body: &str) -> String {
    let signature = "fn @main() -> Int";
    format!(
        "stage @kernel {signature};\nspecialize @kernel {signature} digraph ^main() {{\n{body}\n}}\n"
    )
}

/// Emit the kernel `body` as ppvm text, or return the error message.
fn emit(body: &str) -> Result<String, String> {
    squin::emit::ppvm::emit(&common::kernel("", body), "kernel", "main").map_err(|e| e.to_string())
}

#[test]
fn a_run_time_cell_reads_its_qubit_from_the_register_table() {
    let program = common::instructions(&emit(FLIP_ALL).unwrap());
    for line in [
        "cpu::cpu.heap_alloc 3",
        "cpu::cpu.get_item",
        "cpu::cpu.load u64",
    ] {
        assert!(program.contains(line), "{line}\n{program}");
    }
}

/// Move an ancilla into cell `%k` of a register, with `%k` from a measurement, and free the old cell.
const SWAP_IN: &str = "
    %n = constant 3 -> Int;
    %zero = constant 0 -> Int;
    %c0 = alloc;
    %c1, %m = measure %c0;
    free %c1;
    %bit = is_one %m;
    %k = if %bit () then digraph ^yes() {
      %v = constant 1 -> Int;
      yield %v;
    } else digraph ^no() {
      %w = constant 2 -> Int;
      yield %w;
    } -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %a = alloc;
    %r1, %old = tensor.update %r0 [(%k)] (%a) do digraph ^swap(%q: Wire, %b: Wire) {
      %q1 = x %q;
      yield %b, %q1;
    } -> Tensor[Wire; 3], Wire;
    free %old;
    free_register %r1;
    yield %zero;";

#[test]
fn the_verifier_rejects_two_wire_cells_at_run_time_coordinates() {
    let two = SWAP_IN
        .replace("[(%k)] (%a)", "[(%k), (%zero)]")
        .replace("(%q: Wire, %b: Wire)", "(%q: Wire, %p: Wire)")
        .replace("yield %b, %q1;", "yield %q1, %p;")
        .replace("-> Tensor[Wire; 3], Wire;", "-> Tensor[Wire; 3];")
        .replace("free %old;", "free %a;");
    let program = common::kernel("", &two);
    let stage = program.stage_by_name("kernel").unwrap();
    let stage = program
        .stage(stage)
        .and_then(squin::SquinStage::squin)
        .unwrap();
    let issues = squin::verify(stage).unwrap_err();
    let message = "constant coordinates in an update of two or more wire cells";
    assert!(
        issues
            .iter()
            .any(|issue| issue.to_string().contains(message)),
        "{issues:?}"
    );
}

#[test]
fn ppvm_rejects_a_body_that_yields_another_wire_to_a_run_time_cell() {
    let program = common::kernel("", SWAP_IN);
    let error = squin::emit::ppvm::emit(&program, "kernel", "main").unwrap_err();
    let error = error.to_string();
    assert!(error.contains("yields another wire to its cell"), "{error}");
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_flips_every_cell_of_the_register() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let program = common::check(&text(FLIP_ALL)).unwrap();
    assert_eq!(common::ppvm::run(&program), [One; 3]);
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_flips_the_last_column_of_the_grid() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    let program = common::check(&text(FLIP_COLUMN)).unwrap();
    assert_eq!(
        common::ppvm::run(&program),
        [Zero, Zero, One, Zero, Zero, One]
    );
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_copies_each_run_time_cell_onto_a_fresh_ancilla() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let copied = FLIP_ALL
        .replace(
            "%r1 = tensor.update %r [(%i)] do digraph ^flip(%q: Wire) {",
            "%a = alloc;\n%r1, %a2 = tensor.update %r [(%i)] (%a) do digraph ^flip(%q: Wire, %b: Wire) {",
        )
        .replace(
            "yield %q1;\n      } -> Tensor[Wire; 3];",
            "%q2, %b1 = cx %q1, %b;\nyield %q2, %b1;\n      } -> Tensor[Wire; 3], Wire;\n%a3, %m = measure %a2;\nfree %a3;",
        );
    let program = common::check(&text(&copied)).unwrap();
    assert_eq!(common::ppvm::run(&program), [One; 6]);
}
