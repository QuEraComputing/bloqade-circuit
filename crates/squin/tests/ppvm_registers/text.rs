//! Check the `.sst` text that the ppvm emitter writes for takes and sets on registers.

use super::*;

#[test]
fn a_take_at_a_loop_index_reads_the_register_table() {
    let text = emit(FLIP_TWO).unwrap();
    let table = "cpu::cpu.const u64, 0\n    cpu::cpu.const u64, 1\n    cpu::cpu.const u64, 2\n    cpu::cpu.heap_alloc 3\n    cpu::cpu.store heap_ref,";
    assert!(text.contains(table), "{text}");
    assert!(
        text.contains("cpu::cpu.get_item\n    cpu::cpu.store u64,"),
        "{text}"
    );
    // The gate loads its qubit index from the slot that `get_item` filled.
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let gate = lines
        .iter()
        .position(|line| *line == "circuit::circuit.x")
        .unwrap();
    assert!(lines[gate - 1].starts_with("cpu::cpu.load u64,"), "{text}");
}

#[test]
fn two_loops_over_one_register_share_one_table() {
    let second_loop =
        "%r5 = for %zero..%two step %one (%r3) do digraph ^again(%j: u64, %q: Array[Qubit; 3]) {
      %q2_hole, %b0 = array.take(%q, %j):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
      %b1 = x %b0;
      %q2 = array.set(%q2_hole, %j, %b1):Array[Qubit; 3] -> Array[Qubit; 3];
      yield %q2;
    } -> Array[Qubit; 3];
    %bits = measure_register Z %r5";
    let body = FLIP_TWO.replace("%bits = measure_register Z %r3", second_loop);
    let text = emit(&body).unwrap();
    assert_eq!(text.matches("cpu::cpu.heap_alloc").count(), 1, "{text}");
    assert_eq!(text.matches("cpu::cpu.get_item").count(), 2, "{text}");
}

#[test]
fn a_take_at_a_known_index_needs_no_table() {
    let mut pipeline = Program::new();
    pipeline
        .parse(include_str!("../kernels/address.kirin"))
        .unwrap();
    let text = common::instructions(&ppvm::emit(&pipeline, "kernel", "main").unwrap());
    assert!(!text.contains("heap_alloc"), "{text}");
    // The second set puts the fresh qubit 3 at element 1, so the register measures qubits 0, 3 and 2.
    let order = "cpu::cpu.const u64, 0\n    circuit::circuit.measure\n    cpu::cpu.const u32, 1\n    cpu::cpu.eq u32\n    cpu::cpu.store bool, 3\n    cpu::cpu.const u64, 3\n    circuit::circuit.measure";
    assert!(text.contains(order), "{text}");
}

#[test]
fn a_move_into_an_element_at_a_loop_index_is_an_error() {
    let body = "%n = constant 2 -> u64;
                %zero = constant 0 -> u64;
                %one = constant 1 -> u64;
                %r0 = alloc_register(2) -> Array[Qubit; 2];
                %r3 = for %zero..%n step %one (%r0) do digraph ^body(%k: u64, %r: Array[Qubit; 2]) {
                  %w0 = alloc;
                  %hole, %old = array.take(%r, %k):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
                  %r1 = array.set(%hole, %k, %w0):Array[Qubit; 2] -> Array[Qubit; 2];
                  free %old;
                  yield %r1;
                } -> Array[Qubit; 2];
                free_register %r3;
                %done = constant 0 -> Int; yield %done;";
    // The analysis follows the move on the first run, so the register has no fixed qubits after the loop.
    let error = emit(body).unwrap_err();
    assert!(error.to_string().contains("no known qubit"), "{error}");
}

#[test]
fn an_inner_loop_carries_the_qubit_index_of_a_run_time_qubit() {
    let text = emit(NESTED).unwrap();
    // The take stores the index, the inner loop copies it into its
    // argument at entry, and each run copies the yielded index back.
    assert_eq!(qubit_index_stores(&text), 3, "{text}");
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let gate = lines
        .iter()
        .position(|line| *line == "circuit::circuit.x")
        .unwrap();
    assert!(lines[gate - 1].starts_with("cpu::cpu.load u64,"), "{text}");
}

#[test]
fn an_if_stores_the_qubit_index_of_its_qubit_result() {
    let text = emit(BRANCHED).unwrap();
    // Each arm stores the index of its yield in the slot of the result.
    assert_eq!(qubit_index_stores(&text), 3, "{text}");
}

#[test]
fn the_emitter_rejects_a_swap_of_a_run_time_element_and_a_known_element() {
    let body = "%three = constant 3 -> Int; %zero = constant 0 -> u64; %one = constant 1 -> u64;
        %two = constant 2 -> u64;
        %r0 = alloc_register(3) -> Array[Qubit; 3];
        %r5 = for %zero..%two step %one (%r0) do digraph ^body(%i: u64, %r: Array[Qubit; 3]) {
          %k = constant 2 -> u64;
          %r1, %a = array.take(%r, %i):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
          %r2, %b = array.take(%r1, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
          %r3 = array.set(%r2, %i, %b):Array[Qubit; 3] -> Array[Qubit; 3];
          %r4 = array.set(%r3, %k, %a):Array[Qubit; 3] -> Array[Qubit; 3];
          yield %r4;
        } -> Array[Qubit; 3];
        free_register %r5; %done = constant 0 -> Int; yield %done;";
    // The set at the run-time index puts back another qubit, so the emitter rejects the kernel.
    let result = squin::emit::ppvm::emit(&common::kernel("", body), "kernel", "main");
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn a_run_time_set_rejects_a_qubit_that_an_if_swaps_in() {
    // The then arm swaps in the ancilla, so the register table is wrong on that path.
    let body = "%three = constant 3 -> Int; %zero = constant 0 -> Int;
        %c0 = alloc;
        %m = measure Z %c0;
        %i = if %m () then digraph ^one() { %v = constant 1 -> u64; yield %v; }
          else digraph ^two() { %w = constant 2 -> u64; yield %w; } -> u64;
        %r0 = alloc_register(3) -> Array[Qubit; 3];
        %anc = alloc;
        %hole, %a = array.take(%r0, %i):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
        %pick, %rest = if %m (%a, %anc) then digraph ^t(%x: Qubit, %y: Qubit) { yield %y, %x; }
          else digraph ^e(%x: Qubit, %y: Qubit) { yield %x, %y; } -> Qubit, Qubit;
        %r1 = array.set(%hole, %i, %pick):Array[Qubit; 3] -> Array[Qubit; 3];
        free %rest;
        free_register %r1; yield %zero;";
    let error = squin::emit::ppvm::emit(&common::kernel("", body), "kernel", "main").unwrap_err();
    assert!(
        error.to_string().contains("puts back another qubit"),
        "{error}"
    );
}

/// Count the stores of a qubit index into a `u64` slot.
///
/// The loop indices and the classical indices are `u64` values too. So the
/// count follows the slot that `get_item` fills, and each slot that a copy
/// of a qubit index fills.
fn qubit_index_stores(text: &str) -> usize {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut qubit_slots = std::collections::HashSet::new();
    let mut count = 0;
    for pair in lines.windows(2) {
        let Some(slot) = pair[1].strip_prefix("cpu::cpu.store u64, ") else {
            continue;
        };
        let source = pair[0].strip_prefix("cpu::cpu.load u64, ");
        if pair[0] == "cpu::cpu.get_item" || source.is_some_and(|from| qubit_slots.contains(from)) {
            qubit_slots.insert(slot);
            count += 1;
        }
    }
    count
}
