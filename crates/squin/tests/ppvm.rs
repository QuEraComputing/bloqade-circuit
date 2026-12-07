//! Check the ppvm emitter: its `.sst` text, its bytecode, and the behavior of that bytecode.
//!
//! The tests behind the `ppvm` feature encode each program with ppvm's own
//! encoder. They also run the program on ppvm, so a wrong branch or a wrong
//! qubit index shows as a wrong outcome.

mod common;

use squin::emit::ppvm::{self, PpvmError};

/// Prepare a Bell pair on two qubits and measure both.
const BELL: &str = "
    %a0 = alloc;
    %b0 = alloc;
    %a2 = h %a0;
    %a3, %b2 = cx %a2, %b0;
    %a4, %ra = measure %a3;
    %b3, %rb = measure %b2;
    free %a4;
    free %b3;
    %n = constant 0 -> Int;
    yield %n;";

/// Flip a qubit, measure it, and flip a second qubit when the first reads one.
const CORRECTION: &str = "
    %a0 = alloc;
    %b0 = alloc;
    %a2 = x %a0;
    %a3, %m = measure %a2;
    %one = is_one %m;
    %b1 = if %one (%b0) then digraph ^fix(%t: Wire) {
      %t1 = x %t;
      yield %t1;
    } else digraph ^keep(%e: Wire) {
      yield %e;
    } -> Wire;
    %b2, %mb = measure %b1;
    free %a3;
    free %b2;
    %n = constant 0 -> Int;
    yield %n;";

/// Measure `h` on a fresh ancilla until it reads one.
const UNTIL_ONE: &str = "
    %d0 = alloc;
    %d1 = while (%d0) do digraph ^attempt(%d: Wire) {
      %anc = alloc;
      %p1 = h %anc;
      %p2, %ok = measure %p1;
      free %p2;
      %done = is_one %ok;
      yield %done, %d;
    } -> Wire;
    free %d1;
    %n = constant 0 -> Int;
    yield %n;";

/// Flip one qubit three times in a counted loop, then measure it.
const THREE_FLIPS: &str = "
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %three = constant 3 -> Int;
    %q0 = alloc;
    %q1 = for %zero..%three step %one (%q0) do digraph ^body(%i: Int, %q: Wire) {
      %q2 = x %q;
      yield %q2;
    } -> Wire;
    %q3, %m = measure %q1;
    free %q3;
    %n = constant 0 -> Int;
    yield %n;";

/// Emit the kernel `body` and return its instructions without comments.
fn emit(body: &str) -> Result<String, PpvmError> {
    ppvm::emit(&common::kernel("", body), "kernel", "main").map(|text| common::instructions(&text))
}

#[test]
fn each_statement_marks_its_first_instruction() {
    let text = ppvm::emit(&common::kernel("", BELL), "kernel", "main").unwrap();
    assert!(text.contains("circuit::circuit.h\n"), "{text}");
    let marked = text
        .lines()
        .find(|line| line.contains("// %a2 = h %a0"))
        .unwrap();
    assert_eq!(
        marked.split("//").next().unwrap().trim(),
        "cpu::cpu.const u64, 0"
    );
    assert!(text.contains("// %a3, %b2 = cx %a2, %b0"), "{text}");
    // The emitter writes the return after the kernel graph, so no statement marks it.
    assert!(text.ends_with("    cpu::cpu.ret 0\n}\n"), "{text}");
}

#[test]
fn a_bell_kernel_emits_its_gates_on_two_qubits() {
    let text = emit(BELL).unwrap();
    assert!(text.starts_with("device circuit.n_qubits 2;"), "{text}");
    for expected in [
        "cpu::cpu.const u64, 0\n    circuit::circuit.h",
        "cpu::cpu.const u64, 0\n    cpu::cpu.const u64, 1\n    circuit::circuit.cnot",
        "circuit::circuit.measure\n    cpu::cpu.store u32,",
        "cpu::cpu.ret 0",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
}

#[test]
fn an_if_becomes_a_conditional_branch() {
    let text = emit(CORRECTION).unwrap();
    assert!(
        text.contains("cpu::cpu.const u32, 1\n    cpu::cpu.eq u32"),
        "{text}"
    );
    assert!(text.contains("cpu::cpu.cond_br @l0, @l1"), "{text}");
}

#[test]
fn a_while_loop_branches_back_until_its_flag_holds() {
    let text = emit(UNTIL_ONE).unwrap();
    assert!(text.contains("cpu::cpu.label @l0"), "{text}");
    assert!(text.contains("cpu::cpu.cond_br @l1, @l0"), "{text}");
    // The ancilla index holds the state of the previous run, so each run resets it.
    assert!(text.contains("circuit::circuit.reset"), "{text}");
}

#[test]
fn a_counted_loop_compares_its_index_with_the_end() {
    let text = emit(THREE_FLIPS).unwrap();
    assert!(text.contains("cpu::cpu.lt i64"), "{text}");
    assert!(text.contains("cpu::cpu.add i64"), "{text}");
}

#[test]
fn a_cy_gate_becomes_a_cnot_between_phase_gates() {
    let body = "%c0 = alloc;
                %t0 = alloc;
                %c1, %t1 = cy %c0, %t0;
                free %c1;
                free %t1;
                %n = constant 0 -> Int;
                yield %n;";
    let text = emit(body).unwrap();
    let order = ["circuit.s_adj", "circuit.cnot", "circuit.s\n"];
    let positions: Vec<usize> = order.iter().map(|name| text.find(name).unwrap()).collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
}

#[test]
fn an_invalid_program_is_an_error() {
    let body = "%a0 = alloc;
                %n = constant 0 -> Int;
                yield %n;";
    assert!(matches!(emit(body), Err(PpvmError::Invalid(_))));
}

#[cfg(feature = "ppvm")]
mod bytecode {
    use ppvm_vihaco::measurements::MeasurementOutcome;

    use super::common;

    /// Parse the kernel `body`, run it on ppvm once, and return the outcomes in order.
    fn run(body: &str) -> Vec<MeasurementOutcome> {
        common::ppvm::run(&common::kernel("", body))
    }

    #[test]
    fn a_bell_pair_measures_two_equal_outcomes() {
        for _ in 0..20 {
            let outcomes = run(super::BELL);
            assert_eq!(outcomes.len(), 2);
            assert_eq!(outcomes[0], outcomes[1]);
        }
    }

    #[test]
    fn a_correction_flips_the_second_qubit() {
        let outcomes = run(super::CORRECTION);
        assert_eq!(outcomes, [MeasurementOutcome::One, MeasurementOutcome::One]);
    }

    #[test]
    fn a_while_loop_stops_at_the_first_one() {
        for _ in 0..20 {
            let outcomes = run(super::UNTIL_ONE);
            let (last, earlier) = outcomes.split_last().unwrap();
            assert_eq!(*last, MeasurementOutcome::One);
            assert!(
                earlier
                    .iter()
                    .all(|outcome| *outcome == MeasurementOutcome::Zero)
            );
        }
    }

    #[test]
    fn a_counted_loop_runs_its_body_three_times() {
        assert_eq!(run(super::THREE_FLIPS), [MeasurementOutcome::One]);
    }
}

#[cfg(feature = "ppvm")]
#[test]
fn an_arm_never_takes_the_index_of_a_qubit_that_only_the_other_arm_frees() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    // The then arm frees `%b`. The else arm must give `%m` a new index, because `%b` is still
    // live there. A shared index would reset `%b` to zero before the `cx`.
    let body = "%z = alloc; %z1, %mz = measure %z; free %z1; %c = is_one %mz;
        %q0 = alloc; %b0 = alloc; %b1 = x %b0;
        %q2 = if %c (%q0, %b1) then digraph ^t(%a: Wire, %b: Wire) {
          free %b; yield %a;
        } else digraph ^e(%a: Wire, %b: Wire) {
          %m = alloc; %m1, %b2 = cx %m, %b; %b3, %mb = measure %b2;
          free %b3; free %m1; yield %a;
        } -> Wire;
        free %q2; %n = constant 0 -> Int; yield %n;";
    assert_eq!(common::ppvm::run(&common::kernel("", body)), [Zero, One]);
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_records_independent_measurements_in_text_order() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    // The kernel measures `%b` first in the text, so its zero comes first.
    let body = "%a0 = alloc; %b0 = alloc; %a1 = x %a0;
        %b1, %mb = measure %b0; %a2, %ma = measure %a1;
        free %a2; free %b1; %n = constant 0 -> Int; yield %n;";
    assert_eq!(common::ppvm::run(&common::kernel("", body)), [Zero, One]);
}

#[cfg(feature = "ppvm")]
#[test]
fn an_if_on_a_known_condition_writes_only_the_arm_that_runs() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let body = "%c = constant false -> Bool; %q0 = alloc;
        %q1 = if %c (%q0) then digraph ^t(%a: Wire) {
          %n = alloc; free %a; yield %n;
        } else digraph ^e(%a: Wire) {
          %a1 = x %a; yield %a1;
        } -> Wire;
        %q2, %m = measure %q1; free %q2; %k = constant 0 -> Int; yield %k;";
    let program = common::kernel("", body);
    assert!(!common::gates(&program).contains("reset"));
    assert_eq!(common::ppvm::run(&program), [One]);
}

#[cfg(feature = "ppvm")]
#[test]
fn a_for_with_a_run_time_step_of_zero_runs_its_body_zero_times() {
    use ppvm_vihaco::measurements::MeasurementOutcome::Zero;
    // `%step` comes from a measurement, so only the program learns that it is 0.
    let body = "%z = alloc; %z1, %mz = measure %z; free %z1;
        %zero = constant 0 -> Int; %one = constant 1 -> Int; %three = constant 3 -> Int;
        %c = is_one %mz;
        %step = if %c () then digraph ^t() { %s = constant 1 -> Int; yield %s; }
          else digraph ^e() { %s = constant 0 -> Int; yield %s; } -> Int;
        %q0 = alloc;
        %q1 = for %zero..%three step %step (%q0) do digraph ^body(%i: Int, %q: Wire) {
          %q2 = x %q; yield %q2;
        } -> Wire;
        %q3, %m = measure %q1; free %q3; yield %zero;";
    assert_eq!(common::ppvm::run(&common::kernel("", body)), [Zero, Zero]);
}
