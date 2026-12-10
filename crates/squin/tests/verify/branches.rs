//! Check the rules of `if` statements and their arms.

use super::*;

#[test]
fn a_gate_in_both_arms_of_an_if_passes() {
    let body = with_register(
        "%r1, %a0 = array.take(%r0, %i):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %a1 = if %c (%a0) then digraph ^then(%t: Qubit) {
           %flipped = x %t;
           yield %flipped;
         } else digraph ^else(%e: Qubit) {
           yield %e;
         } -> Qubit;
         %r2 = array.set(%r1, %i, %a1):Array[Qubit; 2] -> Array[Qubit; 2];
         free_register %r2;",
    );
    assert_eq!(violations("%c: Bool", &body), []);
}

#[test]
fn an_if_on_a_measurement_passes() {
    let body = "                %a0 = alloc;
                %bit = measure Z %a0;
                %a1 = alloc;
                %a2 = if %bit (%a1) then digraph ^then(%t: Qubit) {
                  %flipped = x %t;
                  yield %flipped;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Qubit;
                free %a2;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("", body), []);
}

#[test]
fn an_if_that_measures_in_one_arm_passes() {
    let body = "                %a0 = alloc;
                %a1 = if %c (%a0) then digraph ^then(%t: Qubit) {
                  %m = measure Z %t;
                  %t1 = alloc;
                  yield %t1;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Qubit;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("%c: Bool", body), []);
}

#[test]
fn an_if_arm_that_drops_its_qubit_fails() {
    let body = "%a = alloc;
                %n = constant 0 -> Int;
                if %c (%a) then digraph ^then(%t: Qubit) {
                  free %t;
                  yield;
                } else digraph ^else(%e: Qubit) {
                  yield;
                };
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::SingleUse]);
}

#[test]
fn a_qubit_that_a_graph_and_its_if_both_consume_fails() {
    let body = "%a = alloc;
                %n = constant 0 -> Int;
                free %a;
                if %c (%a) then digraph ^then(%t: Qubit) {
                  free %t;
                  yield;
                } else digraph ^else(%e: Qubit) {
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
                %b = if %n (%a) then digraph ^then(%t: Qubit) {
                  yield %t;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Qubit;
                free %b;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}

#[test]
fn an_allocation_and_a_free_in_an_if_arm_pass() {
    let body = "%a0 = alloc;
                %a1 = if %c (%a0) then digraph ^then(%a: Qubit) {
                  %b = alloc;
                  %a2, %b1 = cx %a, %b;
                  free %b1;
                  yield %a2;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Qubit;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("%c: Bool", body), []);
}

#[test]
fn an_if_result_of_the_wrong_type_fails() {
    let body = "%a0 = alloc;
                %a1 = if %c (%a0) then digraph ^then(%a: Qubit) {
                  %b = h %a;
                  yield %b;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Bool;
                %n = constant 0 -> Int;
                yield %n;";
    assert!(rules("%c: Bool", body).contains(&Rule::Type));
}
