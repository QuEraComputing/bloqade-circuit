//! Check the `.sst` text that the ppvm emitter writes for register elements.

use super::*;

#[test]
fn a_borrow_at_a_loop_index_reads_the_register_table() {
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
      %q1, %t, %b0 = borrow %q, %j -> Tensor[Wire; 3; lent=1];
      %b1 = x %b0;
      %q2 = release %q1, %t, %b1 -> Tensor[Wire; 3];
      yield %q2;
    } -> Tensor[Wire; 3];
    %r4, %bits = measure_register %r5";
    let body = FLIP_TWO.replace("%r4, %bits = measure_register %r3", second_loop);
    let text = emit(&body).unwrap();
    assert_eq!(text.matches("cpu::cpu.heap_alloc").count(), 1, "{text}");
    assert_eq!(text.matches("cpu::cpu.get_item").count(), 2, "{text}");
}

#[test]
fn a_borrow_at_a_known_index_needs_no_table() {
    let mut pipeline = Program::new();
    pipeline
        .parse(include_str!("../kernels/address.kirin"))
        .unwrap();
    let text = common::instructions(&ppvm::emit(&pipeline, "kernel", "main").unwrap());
    assert!(!text.contains("heap_alloc"), "{text}");
    // `replace` puts the fresh qubit 3 at element 1, so the register measures qubits 0, 3 and 2.
    let order = "cpu::cpu.const u64, 0\n    circuit::circuit.measure\n    cpu::cpu.store u32, 3\n    cpu::cpu.const u64, 3\n    circuit::circuit.measure";
    assert!(text.contains(order), "{text}");
}

#[test]
fn a_replace_at_a_loop_index_is_an_error() {
    let body = "%n = constant 2 -> Int;
                %zero = constant 0 -> Int;
                %one = constant 1 -> Int;
                %r0 = alloc_register %n -> Tensor[Wire; 2];
                %r3 = for %zero..%n step %one (%r0) do digraph ^body(%k: Int, %r: Tensor[Wire; 2]) {
                  %w0 = alloc;
                  %r1, %old = replace %r, %k, %w0 -> Tensor[Wire; 2];
                  free %old;
                  yield %r1;
                } -> Tensor[Wire; 2];
                free_register %r3;
                yield %zero;";
    let error = emit(body).unwrap_err();
    assert!(matches!(error, PpvmError::Unsupported(_)), "{error}");
    assert!(
        error.to_string().contains("`replace` at an index"),
        "{error}"
    );
}

#[test]
fn an_inner_loop_carries_the_qubit_index_of_a_run_time_wire() {
    let text = emit(NESTED).unwrap();
    // The `borrow` stores the index, the inner loop copies it into its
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
          %r1, %sa, %a = borrow %r, %i -> Tensor[Wire; 3; lent=1];
          %r2, %sb, %b = borrow %r1, %k -> Tensor[Wire; 3; lent=2];
          %r3 = release %r2, %sa, %b -> Tensor[Wire; 3; lent=1];
          %r4 = release %r3, %sb, %a -> Tensor[Wire; 3];
          yield %r4;
        } -> Tensor[Wire; 3];
        free_register %r5; yield %zero;";
    // The emitter cannot follow the qubits after the swap, so it rejects the kernel.
    let result = squin::emit::ppvm::emit(&common::kernel("", body), "kernel", "main");
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn a_release_rejects_a_wire_that_an_if_takes_from_another_slot() {
    // The then arm returns the wire of slot `%sb`, so the release into `%sa` is wrong on that path.
    let body = "%three = constant 3 -> Int; %zero = constant 0 -> Int; %one = constant 1 -> Int;
        %two = constant 2 -> Int;
        %r0 = alloc_register %three -> Tensor[Wire; 3];
        %r5 = for %zero..%two step %one (%r0) do digraph ^body(%i: Int, %r: Tensor[Wire; 3]) {
          %j = add %i, %i -> Int;
          %c = constant true -> Bool;
          %r1, %sa, %a = borrow %r, %i -> Tensor[Wire; 3; lent=1];
          %r2, %sb, %b = borrow %r1, %j -> Tensor[Wire; 3; lent=2];
          %pick, %rest = if %c (%a, %b) then digraph ^t(%x: Wire, %y: Wire) { yield %y, %x; }
            else digraph ^e(%x: Wire, %y: Wire) { yield %x, %y; } -> Wire, Wire;
          %r3 = release %r2, %sa, %pick -> Tensor[Wire; 3; lent=1];
          %r4 = release %r3, %sb, %rest -> Tensor[Wire; 3];
          yield %r4;
        } -> Tensor[Wire; 3];
        free_register %r5; yield %zero;";
    let error = squin::emit::ppvm::emit(&common::kernel("", body), "kernel", "main").unwrap_err();
    assert!(error.to_string().contains("another slot lent"), "{error}");
}
