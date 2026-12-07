//! Run register programs on ppvm and check how their elements move.

use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};

use super::*;

#[test]
fn an_inner_loop_flips_the_cell_three_times() {
    let outcomes = common::ppvm::run(&common::kernel("", NESTED));
    assert_eq!(outcomes, [One, One, Zero]);
}

#[test]
fn an_if_passes_the_cell_to_the_next_gate() {
    let outcomes = common::ppvm::run(&common::kernel("", BRANCHED));
    assert_eq!(outcomes, [Zero, One, One]);
}

#[test]
fn a_loop_flips_the_elements_that_its_index_names() {
    let outcomes = common::ppvm::run(&common::kernel("", FLIP_TWO));
    assert_eq!(outcomes, [One, One, Zero]);
}

#[test]
fn a_swapped_yield_moves_the_qubit_to_the_other_cell() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    // `x` flips the qubit of element 0, and the yield then puts that qubit into element 1.
    let body = "%two = constant 2 -> Int; %zero = constant 0 -> Int; %one = constant 1 -> Int;
        %r0 = alloc_register %two -> Tensor[Wire; 2];
        %r4 = tensor.update %r0 [(%zero), (%one)] do digraph ^swap(%a: Wire, %b: Wire) {
          %a1 = x %a;
          yield %b, %a1;
        } -> Tensor[Wire; 2];
        %r5, %m = measure_register %r4 -> Tensor[Wire; 2], Tensor[MeasurementResult; 2];
        free_register %r5; yield %zero;";
    assert_eq!(common::ppvm::run(&common::kernel("", body)), [Zero, One]);
}
