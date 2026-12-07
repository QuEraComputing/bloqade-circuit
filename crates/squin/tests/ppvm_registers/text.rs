//! Check the `.sst` text that the ppvm emitter writes for register cells.

use super::*;

#[test]
fn a_cell_at_a_loop_index_reads_the_register_table() {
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
        "%r5 = for %zero..%two step %one (%r3) do digraph ^again(%j: Int, %q: Tensor[Wire; 3]) {
      %q2 = tensor.update %q [(%j)] do digraph ^cell(%b0: Wire) {
        %b1 = x %b0;
        yield %b1;
      } -> Tensor[Wire; 3];
      yield %q2;
    } -> Tensor[Wire; 3];
    %r4, %bits = measure_register %r5";
    let body = FLIP_TWO.replace("%r4, %bits = measure_register %r3", second_loop);
    let text = emit(&body).unwrap();
    assert_eq!(text.matches("cpu::cpu.heap_alloc").count(), 1, "{text}");
    assert_eq!(text.matches("cpu::cpu.get_item").count(), 2, "{text}");
}

#[test]
fn a_cell_at_a_known_index_needs_no_table() {
    let mut pipeline = Program::new();
    pipeline
        .parse(include_str!("../kernels/address.kirin"))
        .unwrap();
    let text = common::instructions(&ppvm::emit(&pipeline, "kernel", "main").unwrap());
    assert!(!text.contains("heap_alloc"), "{text}");
    // The second update puts the fresh qubit 3 at element 1, so the register measures qubits 0, 3 and 2.
    let order = "cpu::cpu.const u64, 0\n    circuit::circuit.measure\n    cpu::cpu.store u32, 3\n    cpu::cpu.const u64, 3\n    circuit::circuit.measure";
    assert!(text.contains(order), "{text}");
}

#[test]
fn a_move_into_a_cell_at_a_loop_index_is_an_error() {
    let body = "%n = constant 2 -> Int;
                %zero = constant 0 -> Int;
                %one = constant 1 -> Int;
                %r0 = alloc_register %n -> Tensor[Wire; 2];
                %r3 = for %zero..%n step %one (%r0) do digraph ^body(%k: Int, %r: Tensor[Wire; 2]) {
                  %w0 = alloc;
                  %r1, %old = tensor.update %r [(%k)] (%w0) do digraph ^move(%cell: Wire, %new: Wire) {
                    yield %new, %cell;
                  } -> Tensor[Wire; 2], Wire;
                  free %old;
                  yield %r1;
                } -> Tensor[Wire; 2];
                free_register %r3;
                yield %zero;";
    // The analysis follows the move on the first run, so the register has no fixed qubits after the loop.
    let error = emit(body).unwrap_err();
    assert!(error.to_string().contains("no known qubit"), "{error}");
}

#[test]
fn an_inner_loop_carries_the_qubit_index_of_a_run_time_wire() {
    let text = emit(NESTED).unwrap();
    // The update stores the index, the inner loop copies it into its
    // argument at entry, and each run copies the yielded index back.
    assert_eq!(text.matches("cpu::cpu.store u64,").count(), 3, "{text}");
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let gate = lines
        .iter()
        .position(|line| *line == "circuit::circuit.x")
        .unwrap();
    assert!(lines[gate - 1].starts_with("cpu::cpu.load u64,"), "{text}");
}

#[test]
fn an_if_stores_the_qubit_index_of_its_wire_result() {
    let text = emit(BRANCHED).unwrap();
    // Each arm stores the index of its yield in the slot of the result.
    assert_eq!(text.matches("cpu::cpu.store u64,").count(), 3, "{text}");
}

#[test]
fn the_emitter_rejects_a_swap_of_a_run_time_element_and_a_known_element() {
    let body = "%three = constant 3 -> Int; %zero = constant 0 -> Int; %one = constant 1 -> Int;
        %two = constant 2 -> Int;
        %r0 = alloc_register %three -> Tensor[Wire; 3];
        %r5 = for %zero..%two step %one (%r0) do digraph ^body(%i: Int, %r: Tensor[Wire; 3]) {
          %k = constant 2 -> Int;
          %r4 = tensor.update %r [(%i), (%k)] do digraph ^swap(%a: Wire, %b: Wire) {
            yield %b, %a;
          } -> Tensor[Wire; 3];
          yield %r4;
        } -> Tensor[Wire; 3];
        free_register %r5; yield %zero;";
    // The compiler cannot prove that the two cells differ, so it rejects the kernel.
    let result = squin::emit::ppvm::emit(&common::kernel("", body), "kernel", "main");
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn a_run_time_cell_rejects_a_wire_that_an_if_takes_from_an_extra_port() {
    // The then arm yields the ancilla to the cell, so the register table is wrong on that path.
    let body = "%three = constant 3 -> Int; %zero = constant 0 -> Int;
        %c0 = alloc;
        %c1, %m = measure %c0;
        free %c1;
        %c = is_one %m;
        %i = if %c () then digraph ^one() { %v = constant 1 -> Int; yield %v; }
          else digraph ^two() { %w = constant 2 -> Int; yield %w; } -> Int;
        %r0 = alloc_register %three -> Tensor[Wire; 3];
        %anc = alloc;
        %r1, %rest, %c2 = tensor.update %r0 [(%i)] (%anc, %c) do digraph ^cell(%a: Wire, %b: Wire, %f: Bool) {
          %pick, %other = if %f (%a, %b) then digraph ^t(%x: Wire, %y: Wire) { yield %y, %x; }
            else digraph ^e(%x: Wire, %y: Wire) { yield %x, %y; } -> Wire, Wire;
          yield %pick, %other, %f;
        } -> Tensor[Wire; 3], Wire, Bool;
        free %rest;
        free_register %r1; yield %zero;";
    let error = squin::emit::ppvm::emit(&common::kernel("", body), "kernel", "main").unwrap_err();
    assert!(
        error.to_string().contains("another wire to its cell"),
        "{error}"
    );
}
