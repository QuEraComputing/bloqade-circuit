//! Check that the printer and the parser of squin agree.

mod common;

use kirin::prelude::*;
use squin::Program;

const EVERY_STATEMENT: &str = "
    %n = constant 3 -> Int;
    %i = constant 0 -> Int;
    %half = constant 0.5 -> Float;
    %tiny = constant 1.0e-7 -> f64;
    %flag = constant true -> Bool;
    %next = add %i, %n -> Int;
    %turn = mul %angle, %half -> Float;
    %less = lt %i, %n -> Bool;
    %same = eq %flag, %less -> Bool;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %b0 = alloc;
    %r2, %b1, %turns = tensor.update %r0 [(%i)] (%b0, %angle) do digraph ^cell(%a0: Wire, %b: Wire, %t: Float) {
      %a1 = h %a0;
      %a2 = rz(%t) %a1;
      %a3 = u3(%t, %t, %t) %a2;
      %a4, %b5 = cx %a3, %b;
      yield %a4, %b5, %t;
    } -> Tensor[Wire; 3], Wire, Float;
    %b2, %bit = measure %b1;
    %b3 = reset %b2;
    %r3, %b4 = tensor.update %r2 [(%i)] (%b3) do digraph ^move(%cell: Wire, %new: Wire) {
      yield %new, %cell;
    } -> Tensor[Wire; 3], Wire;
    %r4, %size = length %r3 -> Tensor[Wire; 3];
    %front, %back = split %r4, %i -> Tensor[Wire; ?], Tensor[Wire; ?];
    %r5 = join %front, %back -> Tensor[Wire; ?];
    %r6, %bits = measure_register %r5 -> Tensor[Wire; ?], Tensor[MeasurementResult; ?];
    %c0 = alloc;
    %c1 = if %flag (%c0) then digraph ^then(%t: Wire) {
      yield %t;
    } else digraph ^else(%e: Wire) {
      yield %e;
    } -> Wire;
    %c2 = while (%c1, %half) do digraph ^again(%c: Wire) capture(%h: Float) {
      %stop = constant true -> Bool;
      yield %stop, %c;
    } -> Wire;
    free %c2;
    %first = tensor.get %bits, %i -> MeasurementResult;
    %pair = tensor.new %bit, %first -> Tensor[MeasurementResult; 2];
    %swapped = tensor.set %pair, %i, %bit -> Tensor[MeasurementResult; 2];
    %count = tensor.len %swapped;
    %r7 = pack %b4 -> Tensor[Wire; 1];
    %r8 = for %i..%n step %n (%r7) do digraph ^body(%j: Int, %r: Tensor[Wire; 1]) {
      yield %r;
    } -> Tensor[Wire; 1];
    free_register %r8;
    free_register %r6;
    yield %count;";

#[test]
fn the_printer_gives_text_that_parses_to_the_same_program() {
    let printed = common::kernel("%angle: Float", EVERY_STATEMENT).sprint();
    if let Err(rejected) = common::check(&printed) {
        panic!("{rejected:?}\n{printed}");
    }
    let mut reparsed = Program::new();
    reparsed.parse(&printed).expect("the printed text parses");
    assert_eq!(printed, reparsed.sprint());
}

#[test]
fn the_printer_keeps_the_extra_inputs_and_results_of_an_update() {
    let printed = common::kernel("%angle: Float", EVERY_STATEMENT).sprint();
    assert!(
        printed.contains("[(%i)] (%b3) do digraph ^move("),
        "{printed}"
    );
    assert!(printed.contains("} -> Tensor[Wire; 3], Wire;"), "{printed}");
    assert!(printed.contains("constant 1.0e-7 -> f64;"), "{printed}");
    assert!(printed.contains("%a4, %b5 = cx %a3, %b;"), "{printed}");
}

#[test]
fn the_printer_writes_the_ports_and_the_captures_of_each_graph() {
    let printed = common::kernel("%angle: Float", EVERY_STATEMENT).sprint();
    let lines = [
        "%c1 = if %flag (%c0) then digraph ^then(%t: Wire) {",
        "} else digraph ^else(%e: Wire) {",
        "%c2 = while (%c1, %half) do digraph ^again(%c: Wire) capture(%h: f64) {",
        "%r8 = for %i .. %n step %n (%r7) do digraph ^body(%j: i64, %r: Tensor[Wire; 1]) {",
    ];
    for line in lines {
        assert!(printed.contains(line), "{line}\n{printed}");
    }
}
