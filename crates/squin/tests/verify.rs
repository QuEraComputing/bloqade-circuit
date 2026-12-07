//! Check the verifier rules on small kernels.

mod common;

use kirin::prelude::*;
use squin::SquinStage;
use squin::{Rule, Squin, Violation, verify};

/// Verify the kernel and return the rule of each violation.
fn rules(parameters: &str, body: &str) -> Vec<Rule> {
    violations(parameters, body)
        .into_iter()
        .map(|violation| violation.rule())
        .collect()
}

fn violations(parameters: &str, body: &str) -> Vec<Violation> {
    let pipeline = common::kernel(parameters, body);
    let stage: &StageInfo<Squin> = pipeline
        .stages()
        .next()
        .and_then(SquinStage::squin)
        .expect("the kernel has a stage");
    verify(stage).err().unwrap_or_default()
}

/// Verify the full program `text` and return each violation.
fn text_violations(text: &str) -> Vec<Violation> {
    match common::check(text) {
        Ok(_) => Vec::new(),
        Err(common::Rejected::Invalid(found)) => found,
        Err(error) => panic!("{error:?}\n{text}"),
    }
}

/// Wrap `body` in a kernel that owns the register `%r0` of 2 qubits.
fn with_register(body: &str) -> String {
    format!(
        "%n = constant 2 -> Int;
         %i = constant 0 -> Int;
         %j = constant 1 -> Int;
         %r0 = alloc_register %n -> Tensor[Wire; 2];
         {body}
         yield %n;"
    )
}

#[test]
fn a_borrow_with_its_release_passes() {
    let body = with_register(
        "%r1, %s, %a0 = borrow %r0, %i -> Tensor[Wire; 2; lent=1];
         %a1 = h %a0;
         %r2 = release %r1, %s, %a1 -> Tensor[Wire; 2];
         free_register %r2;",
    );
    assert_eq!(violations("", &body), []);
}

#[test]
fn a_wire_with_two_uses_fails() {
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
fn a_wire_that_nothing_consumes_fails() {
    let body = "%a0 = alloc;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("", body), [Rule::SingleUse]);
}

#[test]
fn a_whole_register_statement_on_a_lent_register_fails() {
    let body = with_register(
        "         %r1, %s, %a0 = borrow %r0, %i -> Tensor[Wire; 2; lent=1];
         %r2, %bits = measure_register %r1 -> Tensor[Wire; 2; lent=1], Tensor[MeasurementResult; 2];
         %r3 = release %r2, %s, %a0 -> Tensor[Wire; 2];
         free_register %r3;
",
    );
    assert_eq!(rules("", &body), [Rule::Type]);
}

#[test]
fn a_replace_moves_a_qubit_to_a_new_position() {
    let body = with_register(
        "%a = alloc;
         %r1, %b = replace %r0, %i, %a -> Tensor[Wire; 2];
         %r2, %c = replace %r1, %j, %b -> Tensor[Wire; 2];
         free %c;
         free_register %r2;",
    );
    assert_eq!(violations("", &body), []);
}

#[test]
fn a_measurement_passes() {
    let body = "                %a0 = alloc;
                %a1, %m = measure %a0;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("", body), []);
}

#[test]
fn a_gate_in_both_arms_of_an_if_passes() {
    let body = with_register(
        "%r1, %s, %a0 = borrow %r0, %i -> Tensor[Wire; 2; lent=1];
         %a1 = if %c (%a0) then digraph ^then(%t: Wire) {
           %flipped = x %t;
           yield %flipped;
         } else digraph ^else(%e: Wire) {
           yield %e;
         } -> Wire;
         %r2 = release %r1, %s, %a1 -> Tensor[Wire; 2];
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
fn an_if_arm_that_reads_a_wire_from_above_fails() {
    let body = "%a = alloc;
                %b = alloc;
                %n = constant 0 -> Int;
                %b1 = if %c (%b) then digraph ^then(%t: Wire) {
                  %t1, %a1 = cx %t, %a;
                  free %a1;
                  yield %t1;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Wire;
                free %b1;
                yield %n;";
    let found = violations("%c: Bool", body);
    let [Violation::OuterRead { value }] = found.as_slice() else {
        panic!("{found:?}");
    };
    assert_eq!(value.name, "%a");
}

#[test]
fn a_while_body_that_reads_an_outer_wire_fails() {
    let body = "%d0 = alloc;
                %b0 = alloc;
                %b1 = while (%b0) do digraph ^attempt(%b: Wire) {
                  %d1, %b2 = cx %d0, %b;
                  free %d1;
                  %done = constant true -> Bool;
                  yield %done, %b2;
                } -> Wire;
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
fn a_loop_that_borrows_and_releases_each_element_passes() {
    let body = with_register(
        "%r3 = for %i..%n step %j (%r0) do digraph ^body(%k: Int, %r: Tensor[Wire; 2]) {
           %r1, %s, %a0 = borrow %r, %k -> Tensor[Wire; 2; lent=1];
           %a1 = h %a0;
           %r2 = release %r1, %s, %a1 -> Tensor[Wire; 2];
           yield %r2;
         } -> Tensor[Wire; 2];
         free_register %r3;",
    );
    assert_eq!(violations("", &body), []);
}

#[test]
fn a_loop_body_that_keeps_a_borrow_open_fails() {
    let body = with_register(
        "%r3 = for %i..%n step %j (%r0) do digraph ^body(%k: Int, %r: Tensor[Wire; 2]) {
           %r1, %s, %a = borrow %r, %k -> Tensor[Wire; 2; lent=1];
           free %a;
           yield %r1;
         } -> Tensor[Wire; 2];
         free_register %r3;",
    );
    let found = rules("", &body);
    assert!(found.contains(&Rule::Type), "{found:?}");
    assert!(found.contains(&Rule::SingleUse), "{found:?}");
}

#[test]
fn a_loop_body_that_consumes_an_outer_wire_fails() {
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
fn a_sum_of_an_integer_and_a_float_fails() {
    let body = "%n = constant 1 -> Int;
                %sum = add %n, %x -> Int;
                yield %sum;";
    assert_eq!(rules("%x: Float", body), [Rule::Type]);
}

#[test]
fn a_comparison_with_an_integer_result_fails() {
    let body = "%n = constant 1 -> Int;
                %less = lt %n, %n -> Int;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}

#[test]
fn a_bottom_wire_cannot_supply_both_operands_of_a_gate() {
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
fn an_if_cannot_hide_wire_ownership_in_any() {
    let body = "%a = alloc;
                %r = if %c (%a) then digraph ^then(%t: Wire) {
                  yield %t;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Any;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::Type, Rule::Type]);
}

#[test]
fn a_function_cannot_return_a_wire_as_an_integer() {
    assert_eq!(rules("", "%a = alloc; yield %a;"), [Rule::Type]);
}

#[test]
fn a_function_must_return_the_declared_number_of_values() {
    for body in ["yield;", "%n = constant 0 -> Int; yield %n, %n;"] {
        assert_eq!(rules("", body), [Rule::Type], "{body}");
    }
}

#[test]
fn a_kernel_graph_must_match_its_declared_parameters() {
    let text = "stage @kernel fn @main(Float) -> Int;
                specialize @kernel fn @main(Float) -> Int digraph ^main(%n: Int) {
                  yield %n;
                }";
    let found = text_violations(text);
    assert_eq!(
        found.iter().map(Violation::rule).collect::<Vec<_>>(),
        [Rule::Type]
    );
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
fn a_graph_port_with_two_uses_fails() {
    let body = "%a0 = alloc;
                %a1, %a2 = if %c (%a0) then digraph ^then(%a: Wire) {
                  %b = h %a;
                  %d = x %a;
                  yield %b, %d;
                } else digraph ^else(%e: Wire) {
                  %f = alloc;
                  yield %e, %f;
                } -> Wire, Wire;
                free %a1;
                free %a2;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::SingleUse]);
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
                %a1 = if %c (%a0) then digraph ^then(%a: Wire) {
                  %b = rz(%x) %a;
                  yield %b;
                } else digraph ^else(%e: Wire) {
                  yield %e;
                } -> Wire;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules("%c: Bool", body), [Rule::Scope]);
}

#[test]
fn a_graph_with_a_captured_angle_passes() {
    let body = "%x = constant 0.5 -> Float;
                %a0 = alloc;
                %a1 = if %c (%a0, %x) then digraph ^then(%a: Wire) capture(%t: Float) {
                  %b = rz(%t) %a;
                  yield %b;
                } else digraph ^else(%e: Wire) capture(%u: Float) {
                  yield %e;
                } -> Wire;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("%c: Bool", body), []);
}

#[test]
fn a_wire_in_the_capture_list_fails() {
    let body = "%d0 = alloc;
                %d1 = while (%d0) do digraph ^attempt() capture(%d: Wire) {
                  %d2 = h %d;
                  %done = constant true -> Bool;
                  yield %done, %d2;
                } -> Wire;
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

#[test]
fn each_read_of_a_measurement_result_gives_a_bool() {
    let body = "                %a0 = alloc;
                %a1, %m = measure %a0;
                %zero = is_zero %m;
                %one = is_one %m;
                %lost = is_lost %m;
                %either = or %zero, %one -> Bool;
                %kept = not %lost -> Bool;
                %sure = and %either, %kept -> Bool;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("", body), []);
}

#[test]
fn a_bitwise_statement_on_mixed_types_fails() {
    let body = "%t = constant true -> Bool;
                %n = constant 0 -> Int;
                %x = and %t, %n -> Bool;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}

#[test]
fn a_for_with_an_edge_port_that_no_result_carries_fails() {
    let body = "%n = constant 3 -> Int;
                %zero = constant 0 -> Int;
                %one = constant 1 -> Int;
                %a0 = alloc;
                %b0 = alloc;
                %a3 = for %zero..%n step %one (%a0, %b0) do digraph ^body(%k: Int, %a: Wire, %b: Wire) {
                  %a1 = h %a;
                  free %b;
                  yield %a1;
                } -> Wire;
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
                %a3 = while (%a0, %b0) do digraph ^again(%a: Wire, %b: Wire) {
                  %b1, %m = measure %b;
                  free %b1;
                  %stop = is_zero %m;
                  yield %stop, %a;
                } -> Wire;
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
