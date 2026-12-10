//! Check the qubits that allocations, array statements and register statements give their qubits.

use super::*;

#[test]
fn a_gate_keeps_the_qubit_of_each_qubit() {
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
         %three = constant 3 -> u64;
         %one = constant 1 -> u64;
         %last = sub %three, %one -> u64;
         %r0 = alloc_register(3) -> Array[Qubit; 3];
         %r2_hole, %a0 = array.take(%r0, %last):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
         %a1 = x %a0;
         %r2 = array.set(%r2_hole, %last, %a1):Array[Qubit; 3] -> Array[Qubit; 3];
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
         %one = constant 1 -> u64;
         %r0 = alloc_register(2) -> Array[Qubit; 2];
         %fresh = alloc;
         %hole, %old = array.take(%r0, %one):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
         %r1 = array.set(%hole, %one, %fresh):Array[Qubit; 2] -> Array[Qubit; 2];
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
fn pack_keeps_the_order_of_the_qubits_and_take_reads_one() {
    let pipeline = program(
        "",
        "%a = alloc;
         %b = alloc;
         %c = alloc;
         %r0 = pack %b, %c, %a -> Array[Qubit; 3];
         %r1, %len = length %r0 -> Array[Qubit; 3];
         %two = constant 2 -> u64;
         %r2, %q = array.take(%r1, %two):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
         %r3 = array.set(%r2, %two, %q):Array[Qubit; 3] -> Array[Qubit; 3];
         free_register %r3;
         %n = constant 0 -> Int;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let [a, b, c, r1, q, n] = facts(
        &pipeline,
        &addresses,
        &["%a", "%b", "%c", "%r1", "%q", "%len"],
    )
    .try_into()
    .unwrap();
    assert_eq!(r1.qubits().unwrap(), [qubit(&b), qubit(&c), qubit(&a)]);
    assert_eq!(qubit(&q), qubit(&a));
    assert_eq!(n, Address::Int(3));
}
