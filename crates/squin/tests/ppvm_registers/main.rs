//! Check how the ppvm emitter updates register cells at fixed and at run-time coordinates.

#[path = "../common/mod.rs"]
mod common;

use kirin::prelude::*;
use squin::Program;
use squin::emit::ppvm::{self, PpvmError};

/// Flip `r[k]` for each `k` in `0..2` of a 3-qubit register, then measure the register.
///
/// The loop index is known only at run time, so the cell wire needs the register table.
const FLIP_TWO: &str = "
    %n = constant 3 -> Int;
    %two = constant 2 -> Int;
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %r3 = for %zero..%two step %one (%r0) do digraph ^body(%k: Int, %r: Tensor[Wire; 3]) {
      %r2 = tensor.update %r [(%k)] do digraph ^cell(%a0: Wire) {
        %a1 = x %a0;
        yield %a1;
      } -> Tensor[Wire; 3];
      yield %r2;
    } -> Tensor[Wire; 3];
    %r4, %bits = measure_register %r3 -> Tensor[Wire; 3], Tensor[MeasurementResult; 3];
    free_register %r4;
    yield %zero;";

/// Flip `r[k]` three times in an inner loop for each `k` in `0..2`, then measure the register.
///
/// The inner loop carries a wire whose qubit is known only at run time.
/// The update passes the capture `%m` to its body as an extra input, and the
/// body passes it to the inner loop as the end of its range.
const NESTED: &str = "
    %n = constant 3 -> Int;
    %two = constant 2 -> Int;
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %r3 = for %zero..%two step %one (%r0, %n) do digraph ^outer(%k: Int, %r: Tensor[Wire; 3]) capture(%m: Int) {
      %r2, %m2 = tensor.update %r [(%k)] (%m) do digraph ^cell(%a0: Wire, %end: Int) {
        %start = constant 0 -> Int;
        %step = constant 1 -> Int;
        %a2 = for %start..%end step %step (%a0) do digraph ^inner(%j: Int, %w: Wire) {
          %w2 = x %w;
          yield %w2;
        } -> Wire;
        yield %a2, %end;
      } -> Tensor[Wire; 3], Int;
      yield %r2;
    } -> Tensor[Wire; 3];
    %r4, %bits = measure_register %r3 -> Tensor[Wire; 3], Tensor[MeasurementResult; 3];
    free_register %r4;
    yield %zero;";

/// Flip `r[k]` once if `k` is 0 and twice in total otherwise, for each `k` in `0..3`.
///
/// An `if` arm flips the cell wire when `k` is 0, and a gate after the `if`
/// flips its wire result. So `r[0]` ends in 0, and the other elements end in 1.
const BRANCHED: &str = "
    %n = constant 3 -> Int;
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %r3 = for %zero..%n step %one (%r0) do digraph ^body(%k: Int, %r: Tensor[Wire; 3]) {
      %origin = constant 0 -> Int;
      %first = eq %k, %origin -> Bool;
      %r2, %f2 = tensor.update %r [(%k)] (%first) do digraph ^cell(%a0: Wire, %f: Bool) {
        %a1 = if %f (%a0) then digraph ^yes(%t: Wire) {
          %t2 = x %t;
          yield %t2;
        } else digraph ^no(%e: Wire) {
          yield %e;
        } -> Wire;
        %a2 = x %a1;
        yield %a2, %f;
      } -> Tensor[Wire; 3], Bool;
      yield %r2;
    } -> Tensor[Wire; 3];
    %r4, %bits = measure_register %r3 -> Tensor[Wire; 3], Tensor[MeasurementResult; 3];
    free_register %r4;
    yield %zero;";

/// Emit the kernel `body` and return its instructions without comments.
fn emit(body: &str) -> Result<String, PpvmError> {
    ppvm::emit(&common::kernel("", body), "kernel", "main").map(|text| common::instructions(&text))
}

#[cfg(feature = "ppvm")]
mod bytecode;
mod text;
