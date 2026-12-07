//! Encode each program with ppvm's own encoder and check its outcomes on ppvm.

use ppvm_vihaco::measurements::MeasurementOutcome;

use super::*;

/// Parse the kernel `body`, run it on ppvm once, and return the outcomes in order.
fn run(body: &str) -> Vec<MeasurementOutcome> {
    common::ppvm::run(&common::kernel("", body))
}

#[test]
fn a_bell_pair_measures_two_equal_outcomes() {
    for _ in 0..20 {
        let outcomes = run(BELL);
        assert_eq!(outcomes.len(), 2);
        assert_eq!(outcomes[0], outcomes[1]);
    }
}

#[test]
fn a_correction_flips_the_second_qubit() {
    let outcomes = run(CORRECTION);
    assert_eq!(outcomes, [MeasurementOutcome::One, MeasurementOutcome::One]);
}

#[test]
fn a_while_loop_stops_at_the_first_one() {
    for _ in 0..20 {
        let outcomes = run(UNTIL_ONE);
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
    assert_eq!(run(THREE_FLIPS), [MeasurementOutcome::One]);
}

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

#[test]
fn ppvm_records_independent_measurements_in_text_order() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    // The kernel measures `%b` first in the text, so its zero comes first.
    let body = "%a0 = alloc; %b0 = alloc; %a1 = x %a0;
        %b1, %mb = measure %b0; %a2, %ma = measure %a1;
        free %a2; free %b1; %n = constant 0 -> Int; yield %n;";
    assert_eq!(common::ppvm::run(&common::kernel("", body)), [Zero, One]);
}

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
