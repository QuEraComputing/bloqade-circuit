//! Check that the printer and the parser of squin agree.

mod common;

use kirin::prelude::*;
use squin::Program;

const EVERY_STATEMENT: &str = "
    %n = constant 3 -> Int;
    %i = constant 0 -> Int;
    %k = constant 0 -> u64;
    %half = constant 0.5 -> Float;
    %tiny = constant 1.0e-7 -> f64;
    %flag = constant true -> Bool;
    %next = add %i, %n -> Int;
    %turn = mul %angle, %half -> Float;
    %less = lt %i, %n -> Bool;
    %same = eq %flag, %less -> Bool;
    %r0 = alloc_register(3) -> Array[Qubit; 3];
    %b0 = alloc;
    %r1, %a0 = array.take(%r0, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
    %a1 = h %a0;
    %a2 = rz(%angle) %a1;
    %a3 = u3(%angle, %angle, %angle) %a2;
    %a4, %b1 = cx %a3, %b0;
    %r2 = array.set(%r1, %k, %a4):Array[Qubit; 3] -> Array[Qubit; 3];
    %bit = measure Z %b1;
    %b2 = alloc;
    %b3 = reset %b2;
    %hole, %b4 = array.take(%r2, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
    %r3 = array.set(%hole, %k, %b3):Array[Qubit; 3] -> Array[Qubit; 3];
    %r4, %size = length %r3 -> Array[Qubit; 3];
    %front, %back = split(1) %r4 -> Array[Qubit; 1], Array[Qubit; 2];
    %r5 = join %front, %back -> Array[Qubit; 3];
    %bits = measure_register Z %r5 -> Array[Bool; 3];
    %c0 = alloc;
    %c1 = if %flag (%c0) then digraph ^then(%t: Qubit) {
      yield %t;
    } else digraph ^else(%e: Qubit) {
      yield %e;
    } -> Qubit;
    %c2 = while (%c1, %half) do digraph ^again(%c: Qubit) capture(%h: Float) {
      %stop = constant true -> Bool;
      yield %stop, %c;
    } -> Qubit;
    free %c2;
    %first = array.get(%bits, %k):Array[Bool; 3] -> Bool;
    %truth = constant true -> Bool;
    %mask = array.splat(%truth):Array[Bool; 2] -> Array[Bool; 2];
    %both = array.and(%mask, %mask, len=2) -> Array[Bool; 2];
    %pair = vector.new(%bit, %first):Vector[Bool] -> Vector[Bool];
    %swapped = vector.set(%pair, %k, %bit):Vector[Bool] -> Vector[Bool];
    %again = vector.get(%swapped, %k):Vector[Bool] -> Bool;
    %indices = vector.new(%k):Vector[u64] -> Vector[u64];
    %picked = vector.to_mask(%indices, len=3) -> Array[Bool; 3];
    %size2 = vector.len(%swapped):Vector[Bool] -> u64;
    %total = add %size, %size2 -> u64;
    %count = add %next, %n -> Int;
    %r7 = pack %b4 -> Array[Qubit; 1];
    %r8 = for %i..%n step %n (%r7) do digraph ^body(%j: Int, %r: Array[Qubit; 1]) {
      yield %r;
    } -> Array[Qubit; 1];
    free_register %r8;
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
fn the_printer_keeps_the_array_type_of_each_array_statement() {
    let printed = common::kernel("%angle: Float", EVERY_STATEMENT).sprint();
    let take = "%hole, %b4 = array . take (%r2, %k) : Array[Qubit; 3] -> Array[Qubit; 3], Qubit;";
    assert!(printed.contains(take), "{printed}");
    let mask = "%picked = vector . to_mask (%indices, len = 3) -> Array[Bool; 3];";
    assert!(printed.contains(mask), "{printed}");
    assert!(printed.contains("constant 1.0e-7 -> f64;"), "{printed}");
    assert!(printed.contains("%a4, %b1 = cx %a3, %b0;"), "{printed}");
}

#[test]
fn the_printer_writes_the_ports_and_the_captures_of_each_graph() {
    let printed = common::kernel("%angle: Float", EVERY_STATEMENT).sprint();
    let lines = [
        "%c1 = if %flag (%c0) then digraph ^then(%t: Qubit) {",
        "} else digraph ^else(%e: Qubit) {",
        "%c2 = while (%c1, %half) do digraph ^again(%c: Qubit) capture(%h: f64) {",
        "%r8 = for %i .. %n step %n (%r7) do digraph ^body(%j: i64, %r: Array[Qubit; 1]) {",
    ];
    for line in lines {
        assert!(printed.contains(line), "{line}\n{printed}");
    }
}
