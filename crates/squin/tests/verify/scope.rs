//! Check the scope rule, the capture rule and the cycle check of graphs.

use super::*;

#[test]
fn an_if_arm_that_reads_a_qubit_from_above_fails() {
    let body = "%a = alloc;
                %b = alloc;
                %n = constant 0 -> Int;
                %b1 = if %c (%b) then digraph ^then(%t: Qubit) {
                  %t1, %a1 = cx %t, %a;
                  free %a1;
                  yield %t1;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Qubit;
                free %b1;
                yield %n;";
    let found = violations("%c: Bool", body);
    let [Violation::OuterRead { value }] = found.as_slice() else {
        panic!("{found:?}");
    };
    assert_eq!(value.name, "%a");
}

#[test]
fn a_while_body_that_reads_an_outer_qubit_fails() {
    let body = "%d0 = alloc;
                %b0 = alloc;
                %b1 = while (%b0) do digraph ^attempt(%b: Qubit) {
                  %d1, %b2 = cx %d0, %b;
                  free %d1;
                  %done = constant true -> Bool;
                  yield %done, %b2;
                } -> Qubit;
                free %b1;
                %n = constant 0 -> Int;
                yield %n;";
    let found = violations("", body);
    let [Violation::OuterRead { value }] = found.as_slice() else {
        panic!("{found:?}");
    };
    assert_eq!(value.name, "%d0");
}

#[test]
fn a_loop_body_that_consumes_an_outer_qubit_fails() {
    let body = with_register(
        "%a = alloc;
         for %i..%n step %j () do digraph ^body(%k: Int) {
           free %a;
           yield;
         };
         free_register %r0;",
    );
    assert_eq!(rules("", &body), [Rule::Scope]);
}

#[test]
fn a_kernel_graph_with_a_capture_fails() {
    let text = "stage @kernel fn @main() -> Int;
                specialize @kernel fn @main() -> Int digraph ^main() capture(%t: Int) {
                  yield %t;
                }";
    let found = text_violations(text);
    let [Violation::KernelCapture { value }] = found.as_slice() else {
        panic!("{found:?}");
    };
    assert_eq!(value.name, "%t");
}

#[test]
fn a_graph_with_a_cycle_fails() {
    // Kirin accepts a cyclic digraph as IR, so the verifier must reject it.
    let body = "%a0 = alloc;
                %x, %y = cx %a0, %z;
                %z = h %y;
                free %x;
                %n = constant 0 -> Int;
                yield %n;";
    let found = violations("", body);
    assert!(
        matches!(found.as_slice(), [Violation::GraphCycle { .. }]),
        "{found:?}"
    );
}

#[test]
fn a_graph_that_reads_an_outer_angle_without_a_capture_fails() {
    let body = "%x = constant 0.5 -> Float;
                %a0 = alloc;
                %a1 = if %c (%a0) then digraph ^then(%a: Qubit) {
                  %b = rz(%x) %a;
                  yield %b;
                } else digraph ^else(%e: Qubit) {
                  yield %e;
                } -> Qubit;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::Scope]);
}

#[test]
fn a_graph_with_a_captured_angle_passes() {
    let body = "%x = constant 0.5 -> Float;
                %a0 = alloc;
                %a1 = if %c (%a0, %x) then digraph ^then(%a: Qubit) capture(%t: Float) {
                  %b = rz(%t) %a;
                  yield %b;
                } else digraph ^else(%e: Qubit) capture(%u: Float) {
                  yield %e;
                } -> Qubit;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("%c: Bool", body), []);
}

#[test]
fn a_qubit_in_the_capture_list_fails() {
    let body = "%d0 = alloc;
                %d1 = while (%d0) do digraph ^attempt() capture(%d: Qubit) {
                  %d2 = h %d;
                  %done = constant true -> Bool;
                  yield %done, %d2;
                } -> Qubit;
                free %d1;
                %n = constant 0 -> Int;
                yield %n;";
    let found = violations("", body);
    // The loop also has a result and no edge port to carry it.
    let captures = found.iter().filter_map(|violation| match violation {
        Violation::LinearCapture { value, .. } => Some(value.name.as_str()),
        _ => None,
    });
    assert_eq!(captures.collect::<Vec<_>>(), ["%d"], "{found:?}");
}
