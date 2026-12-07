//! Check the qubits that allocations, tensor updates and register statements give their wires.

use super::*;

#[test]
fn a_gate_keeps_the_qubit_of_each_wire() {
    let pipeline = program(
        "",
        "%a0 = alloc;
         %b0 = alloc;
         %a1 = h %a0;
         %a2, %b1 = cx %a1, %b0;
         free %a2;
         free %b1;
         %n = constant 0 -> Int;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let [a0, b0, a1, a2, b1] = facts(&pipeline, &addresses, &["%a0", "%b0", "%a1", "%a2", "%b1"])
        .try_into()
        .unwrap();
    assert_eq!(qubit(&a0), qubit(&a1));
    assert_eq!(qubit(&a0), qubit(&a2));
    assert_eq!(qubit(&b0), qubit(&b1));
    assert_ne!(qubit(&a0), qubit(&b0));
}

#[test]
fn an_update_at_a_computed_index_takes_that_element() {
    let pipeline = program(
        "",
        "%n = constant 3 -> Int;
         %one = constant 1 -> Int;
         %last = sub %n, %one -> Int;
         %r0 = alloc_register %n -> Tensor[Wire; 3];
         %r2 = tensor.update %r0 [(%last)] do digraph ^cell(%a0: Wire) {
           %a1 = x %a0;
           yield %a1;
         } -> Tensor[Wire; 3];
         free_register %r2;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let [r0, a1, r2] = facts(&pipeline, &addresses, &["%r0", "%a1", "%r2"])
        .try_into()
        .unwrap();
    let elements = r0.qubits().expect("the register has known qubits").to_vec();
    assert_eq!(elements.len(), 3);
    assert_eq!(qubit(&a1), elements[2]);
    assert_eq!(r2, r0);
}

#[test]
fn an_update_moves_a_fresh_qubit_into_the_register() {
    let pipeline = program(
        "",
        "%n = constant 2 -> Int;
         %one = constant 1 -> Int;
         %r0 = alloc_register %n -> Tensor[Wire; 2];
         %fresh = alloc;
         %r1, %old = tensor.update %r0 [(%one)] (%fresh) do digraph ^move(%cell: Wire, %new: Wire) {
           yield %new, %cell;
         } -> Tensor[Wire; 2], Wire;
         free %old;
         free_register %r1;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let [r0, fresh, r1, old] = facts(&pipeline, &addresses, &["%r0", "%fresh", "%r1", "%old"])
        .try_into()
        .unwrap();
    let before = r0.qubits().unwrap();
    let after = r1.qubits().unwrap();
    assert_eq!(qubit(&old), before[1]);
    assert_eq!(after, [before[0], qubit(&fresh)]);
}

#[test]
fn pack_split_and_join_keep_the_order_of_the_qubits() {
    let pipeline = program(
        "",
        "%a = alloc;
         %b = alloc;
         %c = alloc;
         %r0 = pack %a, %b, %c -> Tensor[Wire; 3];
         %one = constant 1 -> Int;
         %front, %back = split %r0, %one -> Tensor[Wire; ?], Tensor[Wire; ?];
         %r1 = join %back, %front -> Tensor[Wire; ?];
         %r2, %n = length %r1 -> Tensor[Wire; ?];
         free_register %r2;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let [a, b, c, r1, n] = facts(&pipeline, &addresses, &["%a", "%b", "%c", "%r1", "%n"])
        .try_into()
        .unwrap();
    assert_eq!(r1.qubits().unwrap(), [qubit(&b), qubit(&c), qubit(&a)]);
    assert_eq!(n, Address::Int(3));
}

#[test]
fn a_register_with_a_size_argument_has_no_known_qubits() {
    let pipeline = program(
        "%size: Int",
        "%r0 = alloc_register %size -> Tensor[Wire; ?];
         %r1, %n = length %r0 -> Tensor[Wire; ?];
         free_register %r1;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    assert_eq!(addresses.of(value(&pipeline, "%r0")), Address::Top);
}
