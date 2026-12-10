//! Check `array.take` and `array.set` at known and at run-time indices, and the classical arrays.

mod common;

use squin::Rule;

const BELL: &str = include_str!("../examples/bell.kirin");

/// Flip element `i` of a 3-qubit register for each `i` in `0..3`.
const FLIP_ALL: &str = "
    %zero = constant 0 -> Int;
    %start = constant 0 -> u64;
    %n = constant 3 -> u64;
    %one = constant 1 -> u64;
    %r0 = alloc_register(3) -> Array[Qubit; 3];
    %r2 = for %start..%n step %one (%r0) do digraph ^body(%i: u64, %r: Array[Qubit; 3]) {
      %hole, %q = array.take(%r, %i):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
      %q1 = x %q;
      %r1 = array.set(%hole, %i, %q1):Array[Qubit; 3] -> Array[Qubit; 3];
      yield %r1;
    } -> Array[Qubit; 3];
    %bits = measure_register Z %r2 -> Array[Bool; 3];
    yield %zero;";

/// Move an ancilla into element `%k` of a register, with `%k` from a measurement, and free the old qubit.
const SWAP_IN: &str = "
    %zero = constant 0 -> Int;
    %c0 = alloc;
    %m = measure Z %c0;
    %k = if %m () then digraph ^yes() {
      %v = constant 1 -> u64;
      yield %v;
    } else digraph ^no() {
      %w = constant 2 -> u64;
      yield %w;
    } -> u64;
    %r0 = alloc_register(3) -> Array[Qubit; 3];
    %a = alloc;
    %hole, %q = array.take(%r0, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
    %q1 = x %q;
    %r1 = array.set(%hole, %k, %a):Array[Qubit; 3] -> Array[Qubit; 3];
    free %q1;
    free_register %r1;
    yield %zero;";

/// Return the rules that the verifier finds broken in `text`.
fn broken(text: &str) -> Vec<Rule> {
    match common::check(text) {
        Err(common::Rejected::Invalid(issues)) => issues.iter().map(|issue| issue.rule()).collect(),
        other => panic!("The verifier must reject the kernel: {:?}", other.err()),
    }
}

/// Return the kernel text of `body` with a `@kernel` stage, as `common::check` reads it.
fn text(body: &str) -> String {
    let signature = "fn @main() -> Int";
    format!(
        "stage @kernel {signature};\nspecialize @kernel {signature} digraph ^main() {{\n{body}\n}}\n"
    )
}

#[test]
fn the_verifier_rejects_a_second_take_and_an_index_past_the_end() {
    let twice = BELL.replace("%one = constant 1 -> u64", "%one = constant 0 -> u64");
    assert!(broken(&twice).contains(&Rule::Hole));
    for index in ["2", "-1"] {
        let outside = BELL.replace("constant 1 -> u64", &format!("constant {index} -> u64"));
        assert!(broken(&outside).contains(&Rule::Type), "{index}");
    }
}

#[test]
fn the_verifier_rejects_a_qubit_with_two_uses_and_a_set_into_a_full_element() {
    let reused = BELL.replace("array.set(%r3, %one, %b1)", "array.set(%r3, %one, %a2)");
    assert!(broken(&reused).contains(&Rule::SingleUse));
    let full = BELL.replace("array.set(%r2, %zero, %a2)", "array.set(%r2, %one, %a2)");
    assert!(broken(&full).contains(&Rule::Hole));
}

#[test]
fn the_verifier_keeps_run_time_holes_exact() {
    let unmatched = FLIP_ALL.replace(
        "%r1 = array.set(%hole, %i, %q1)",
        "%c1 = constant 1 -> u64;\n%j = add %i, %c1 -> u64;\n%r1 = array.set(%hole, %j, %q1)",
    );
    assert!(broken(&text(&unmatched)).contains(&Rule::Hole));
    let second = FLIP_ALL.replace(
        "%q1 = x %q;",
        "%c1 = constant 1 -> u64;\n%h2, %p = array.take(%hole, %c1):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;\n%q1 = x %q;\nfree %p;",
    );
    assert!(broken(&text(&second)).contains(&Rule::Hole));
}

#[test]
fn the_verifier_rejects_a_register_with_a_hole_as_a_loop_input() {
    let early = FLIP_ALL
        .replace(
            "%r2 = for %start..%n step %one (%r0)",
            "%r9, %t = array.take(%r0, %one):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;\nfree %t;\n%r2 = for %start..%n step %one (%r9)",
        );
    assert!(broken(&text(&early)).contains(&Rule::Hole));
}

#[test]
fn a_take_at_a_run_time_index_reads_its_qubit_from_the_register_table() {
    let program = common::kernel("", FLIP_ALL);
    let text = squin::emit::ppvm::emit(&program, "kernel", "main").unwrap();
    let program = common::instructions(&text);
    for line in [
        "cpu::cpu.heap_alloc 3",
        "cpu::cpu.get_item",
        "cpu::cpu.load u64",
    ] {
        assert!(program.contains(line), "{line}\n{program}");
    }
}

#[test]
fn ppvm_rejects_a_set_at_a_run_time_index_with_another_qubit() {
    let program = common::kernel("", SWAP_IN);
    let error = squin::emit::ppvm::emit(&program, "kernel", "main").unwrap_err();
    let error = error.to_string();
    assert!(error.contains("puts back another qubit"), "{error}");
}

#[cfg(feature = "ppvm")]
#[test]
fn the_bell_measurements_agree() {
    let outcomes = common::ppvm::run(&common::check(BELL).unwrap());
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0], outcomes[1]);
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_flips_every_element_of_the_register() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let program = common::check(&text(FLIP_ALL)).unwrap();
    assert_eq!(common::ppvm::run(&program), [One; 3]);
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_copies_each_run_time_element_onto_a_fresh_ancilla() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let copied = FLIP_ALL.replace(
        "%r1 = array.set(%hole, %i, %q1)",
        "%a = alloc;\n%q2, %a1 = cx %q1, %a;\n%m = measure Z %a1;\n\n%r1 = array.set(%hole, %i, %q2)",
    );
    let program = common::check(&text(&copied)).unwrap();
    assert_eq!(common::ppvm::run(&program), [One; 6]);
}

#[cfg(feature = "ppvm")]
#[test]
fn a_classical_set_keeps_the_input_array() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let program = common::kernel(
        "",
        "
        %zero = constant 0 -> Int;
        %k = constant 0 -> u64;
        %off = constant false -> Bool;
        %on = constant true -> Bool;
        %input = array.splat(%off):Array[Bool; 2] -> Array[Bool; 2];
        %out = array.set(%input, %k, %on):Array[Bool; 2] -> Array[Bool; 2];
        %both = array.and(%out, %out, len=2) -> Array[Bool; 2];
        %before = array.get(%input, %k):Array[Bool; 2] -> Bool;
        %after = array.get(%both, %k):Array[Bool; 2] -> Bool;
        %changed = xor %before, %after -> Bool;
        %q = alloc;
        %q1 = if %changed (%q) then digraph ^yes(%a: Qubit) { %x = x %a; yield %x; }
            else digraph ^no(%b: Qubit) { yield %b; } -> Qubit;
        %m = measure Z %q1;
yield %zero;",
    );
    assert_eq!(common::ppvm::run(&program), [One]);
}
