//! Check the use count of qubits and registers, and the holes that `array.take` leaves in a register.

use super::*;

#[test]
fn a_take_and_a_set_pass() {
    let body = with_register(
        "%r2_hole, %a0 = array.take(%r0, %i):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %a1 = h %a0;
         %r2 = array.set(%r2_hole, %i, %a1):Array[Qubit; 2] -> Array[Qubit; 2];
         free_register %r2;",
    );
    assert_eq!(violations("", &body), []);
}

#[test]
fn a_qubit_with_two_uses_fails() {
    let body = "%a0 = alloc;
                %a1 = h %a0;
                %a2 = x %a0;
                free %a1;
                free %a2;
                %n = constant 0 -> Int;
                yield %n;";
    let found = violations("", body);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), Rule::SingleUse);
    assert!(found[0].to_string().contains("%a0"), "{found:?}");
}

#[test]
fn a_qubit_that_nothing_consumes_fails() {
    let body = "%a0 = alloc;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("", body), [Rule::SingleUse]);
}

#[test]
fn a_take_and_a_set_move_a_qubit_to_a_new_position() {
    let body = with_register(
        "%a = alloc;
         %h1, %b = array.take(%r0, %i):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %r1 = array.set(%h1, %i, %a):Array[Qubit; 2] -> Array[Qubit; 2];
         %h2, %c = array.take(%r1, %j):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %r2 = array.set(%h2, %j, %b):Array[Qubit; 2] -> Array[Qubit; 2];
         free %c;
         free_register %r2;",
    );
    assert_eq!(violations("", &body), []);
}

#[test]
fn a_measurement_passes() {
    let body = "                %a0 = alloc;
                %m = measure Z %a0;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("", body), []);
}

#[test]
fn a_bottom_qubit_cannot_supply_both_operands_of_a_gate() {
    let body = "%b, %c = cx %a, %a;
                free %b;
                free %c;
                %n = constant 0 -> Int;
                yield %n;";
    assert!(rules("%a: Bottom", body).contains(&Rule::Type), "{body}");
}

#[test]
fn packing_wires_cannot_hide_register_ownership_in_any() {
    let body = "%a = alloc;
                %r = pack %a -> Any;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}

#[test]
fn an_if_cannot_hide_qubit_ownership_in_any() {
    let body = "%a = alloc;
                %r = if %c (%a) then digraph ^then(%t: Qubit) {
                  yield %t;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Any;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::Type, Rule::Type]);
}

#[test]
fn a_graph_port_with_two_uses_fails() {
    let body = "%a0 = alloc;
                %a1, %a2 = if %c (%a0) then digraph ^then(%a: Qubit) {
                  %b = h %a;
                  %d = x %a;
                  yield %b, %d;
                } else digraph ^else(%e: Qubit) {
                  %f = alloc;
                  yield %e, %f;
                } -> Qubit, Qubit;
                free %a1;
                free %a2;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::SingleUse]);
}

/// Return the rules that `body` breaks, after a register `%r0` of two qubits and the indices `%i = 0` and `%j = 1`.
fn hole_rules(body: &str) -> Vec<Rule> {
    rules("", &with_register(body))
}

#[test]
fn a_second_take_from_one_element_fails() {
    let body = "%h1, %a = array.take(%r0, %i):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %h2, %b = array.take(%h1, %i):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %v1 = array.set(%h2, %i, %a):Array[Qubit; 2] -> Array[Qubit; 2];
         free %b;
         free_register %v1;";
    assert!(
        hole_rules(body).contains(&Rule::Hole),
        "{:?}",
        hole_rules(body)
    );
}

#[test]
fn a_set_into_a_full_element_fails() {
    let body = "%a = alloc;
         %r1 = array.set(%r0, %j, %a):Array[Qubit; 2] -> Array[Qubit; 2];
         free_register %r1;";
    assert_eq!(hole_rules(body), [Rule::Hole]);
}

#[test]
fn a_measurement_of_a_register_with_a_hole_fails() {
    let body = "%h1, %a = array.take(%r0, %j):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         free %a;
         %bits = measure_register Z %h1 -> Array[Bool; 2];
";
    let found = violations("", &with_register(body));
    assert_eq!(
        found.iter().map(|v| v.rule()).collect::<Vec<_>>(),
        [Rule::Hole]
    );
    assert!(
        found[0].to_string().contains("%h1 has holes at 1"),
        "{found:?}"
    );
}

#[test]
fn a_take_of_a_classical_element_fails() {
    let body = "%bits = measure_register Z %r0 -> Array[Bool; 2];
         %rest, %m = array.take(%bits, %i):Array[Bool; 2] -> Array[Bool; 2], Bool;";
    assert!(rules("", &with_register(body)).contains(&Rule::Type));
}

#[test]
fn an_index_past_the_end_fails() {
    let body = "%two = constant 2 -> u64;
         %h1, %a = array.take(%r0, %two):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %r1 = array.set(%h1, %two, %a):Array[Qubit; 2] -> Array[Qubit; 2];
         free_register %r1;";
    assert!(
        hole_rules(body).contains(&Rule::Type),
        "{:?}",
        hole_rules(body)
    );
}
