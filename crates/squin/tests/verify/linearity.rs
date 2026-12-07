//! Check the use count of wires and registers, and the tensor updates of register elements.

use super::*;

#[test]
fn a_one_cell_update_passes() {
    let body = with_register(
        "%r2 = tensor.update %r0 [(%i)] do digraph ^cell(%a0: Wire) {
           %a1 = h %a0;
           yield %a1;
         } -> Tensor[Wire; 2];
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
fn an_update_moves_a_qubit_to_a_new_position() {
    let body = with_register(
        "%a = alloc;
         %r1, %b = tensor.update %r0 [(%i)] (%a) do digraph ^first(%x: Wire, %y: Wire) {
           yield %y, %x;
         } -> Tensor[Wire; 2], Wire;
         %r2, %c = tensor.update %r1 [(%j)] (%b) do digraph ^second(%x: Wire, %y: Wire) {
           yield %y, %x;
         } -> Tensor[Wire; 2], Wire;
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
