//! Check the rules of `if` statements and their arms.

use super::*;

#[test]
fn a_gate_in_both_arms_of_an_if_passes() {
    let body = with_register(
        "%r2, %c1 = tensor.update %r0 [(%i)] (%c) do digraph ^cell(%a0: Wire, %b: Bool) {
           %a1 = if %b (%a0) then digraph ^then(%t: Wire) {
             %flipped = x %t;
             yield %flipped;
           } else digraph ^else(%e: Wire) {
             yield %e;
           } -> Wire;
           yield %a1, %b;
         } -> Tensor[Wire; 2], Bool;
         free_register %r2;",
    );
    assert_eq!(violations("%c: Bool", &body), []);
}

#[test]
fn an_if_on_a_read_measurement_result_passes() {
    let body = "                %a0 = alloc;
                %a1, %bit = measure %a0;
                %one = is_one %bit;
                %a2 = if %one (%a1) then digraph ^then(%t: Wire) {
                  %flipped = x %t;
                  yield %flipped;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Wire;
                free %a2;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("", body), []);
}

#[test]
fn an_if_that_measures_in_one_arm_passes() {
    let body = "                %a0 = alloc;
                %a1 = if %c (%a0) then digraph ^then(%t: Wire) {
                  %t1, %m = measure %t;
                  yield %t1;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Wire;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("%c: Bool", body), []);
}

#[test]
fn an_if_arm_that_drops_its_wire_fails() {
    let body = "%a = alloc;
                %n = constant 0 -> Int;
                if %c (%a) then digraph ^then(%t: Wire) {
                  free %t;
                  yield;
                } else digraph ^else(%e: Wire) {
                  yield;
                };
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::SingleUse]);
}

#[test]
fn a_wire_that_a_graph_and_its_if_both_consume_fails() {
    let body = "%a = alloc;
                %n = constant 0 -> Int;
                free %a;
                if %c (%a) then digraph ^then(%t: Wire) {
                  free %t;
                  yield;
                } else digraph ^else(%e: Wire) {
                  free %e;
                  yield;
                };
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::SingleUse]);
}

#[test]
fn an_if_on_an_integer_fails() {
    let body = "%a = alloc;
                %n = constant 0 -> Int;
                %b = if %n (%a) then digraph ^then(%t: Wire) {
                  yield %t;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Wire;
                free %b;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}

#[test]
fn an_allocation_and_a_free_in_an_if_arm_pass() {
    let body = "%a0 = alloc;
                %a1 = if %c (%a0) then digraph ^then(%a: Wire) {
                  %b = alloc;
                  %a2, %b1 = cx %a, %b;
                  free %b1;
                  yield %a2;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Wire;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("%c: Bool", body), []);
}

#[test]
fn an_if_result_of_the_wrong_type_fails() {
    let body = "%a0 = alloc;
                %a1 = if %c (%a0) then digraph ^then(%a: Wire) {
                  %b = h %a;
                  yield %b;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> MeasurementResult;
                %n = constant 0 -> Int;
                yield %n;";
    assert!(rules("%c: Bool", body).contains(&Rule::Type));
}

#[test]
fn an_if_on_a_raw_measurement_result_fails() {
    // A result can also report a lost atom, so the program must read it first.
    let body = "                %a0 = alloc;
                %a1, %m = measure %a0;
                %a3 = if %m (%a1) then digraph ^then(%t: Wire) {
                  yield %t;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Wire;
                free %a3;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}
