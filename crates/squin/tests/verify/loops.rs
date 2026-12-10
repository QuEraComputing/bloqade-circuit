//! Check the rules of `for` and `while` statements and their loop graphs.

use super::*;

#[test]
fn a_loop_that_updates_each_element_passes() {
    let body = with_register(
        "%r3 = for %i..%len step %j (%r0) do digraph ^body(%k: u64, %r: Array[Qubit; 2]) {
           %r2_hole, %a0 = array.take(%r, %k):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
           %a1 = h %a0;
           %r2 = array.set(%r2_hole, %k, %a1):Array[Qubit; 2] -> Array[Qubit; 2];
           yield %r2;
         } -> Array[Qubit; 2];
         free_register %r3;",
    );
    assert_eq!(violations("", &body), []);
}

#[test]
fn a_for_with_an_edge_port_that_no_result_carries_fails() {
    let body = "%n = constant 3 -> Int;
                %zero = constant 0 -> Int;
                %one = constant 1 -> Int;
                %a0 = alloc;
                %b0 = alloc;
                %a3 = for %zero..%n step %one (%a0, %b0) do digraph ^body(%k: Int, %a: Qubit, %b: Qubit) {
                  %a1 = h %a;
                  free %b;
                  yield %a1;
                } -> Qubit;
                free %a3;
                yield %n;";
    let found = violations("", body);
    assert!(
        matches!(
            found.as_slice(),
            [Violation::Carried {
                carried: 2,
                results: 1,
                ..
            }]
        ),
        "{found:?}"
    );
    assert!(found[0].to_string().contains("%a3"), "{}", found[0]);
}

#[test]
fn a_while_with_an_edge_port_that_no_result_carries_fails() {
    let body = "                %a0 = alloc;
                %b0 = alloc;
                %a3 = while (%a0, %b0) do digraph ^again(%a: Qubit, %b: Qubit) {
                  %m = measure Z %b;
                  %stop = not %m -> Bool;
                  yield %stop, %a;
                } -> Qubit;
                free %a3;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}

#[test]
fn a_constant_loop_step_must_be_positive() {
    for step in ["0", "-1"] {
        let body = format!(
            "%zero = constant 0 -> Int; %two = constant 2 -> Int; %step = constant {step} -> Int;
             %n = for %zero..%two step %step () do digraph ^body(%i: Int) {{ yield; }};
             yield %zero;"
        );
        assert_eq!(rules("", &body), [Rule::Type], "step {step}");
    }
}
