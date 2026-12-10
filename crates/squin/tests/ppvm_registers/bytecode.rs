//! Run register programs on ppvm and check how their elements move.

use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};

use super::*;

#[test]
fn an_inner_loop_flips_the_element_three_times() {
    let outcomes = common::ppvm::run(&common::kernel("", NESTED));
    assert_eq!(outcomes, [One, One, Zero]);
}

#[test]
fn an_if_passes_the_taken_qubit_to_the_next_gate() {
    let outcomes = common::ppvm::run(&common::kernel("", BRANCHED));
    assert_eq!(outcomes, [Zero, One, One]);
}

#[test]
fn a_loop_flips_the_elements_that_its_index_names() {
    let outcomes = common::ppvm::run(&common::kernel("", FLIP_TWO));
    assert_eq!(outcomes, [One, One, Zero]);
}

#[test]
fn swapped_sets_move_the_qubit_to_the_other_element() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    // `x` flips the qubit of element 0, and the sets then put that qubit into element 1.
    let body = "%two = constant 2 -> Int; %zero = constant 0 -> u64; %one = constant 1 -> u64;
        %r0 = alloc_register(2) -> Array[Qubit; 2];
        %r1, %a = array.take(%r0, %zero):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
        %r2, %b = array.take(%r1, %one):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
        %a1 = x %a;
        %r3 = array.set(%r2, %zero, %b):Array[Qubit; 2] -> Array[Qubit; 2];
        %r4 = array.set(%r3, %one, %a1):Array[Qubit; 2] -> Array[Qubit; 2];
        %m = measure_register Z %r4 -> Array[Bool; 2];
%done = constant 0 -> Int; yield %done;";
    assert_eq!(common::ppvm::run(&common::kernel("", body)), [Zero, One]);
}
