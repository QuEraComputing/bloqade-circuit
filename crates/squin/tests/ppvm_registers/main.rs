//! Check how the ppvm emitter takes and sets register elements at fixed and at run-time indices.

#[path = "../common/mod.rs"]
mod common;

use kirin::prelude::*;
use squin::Program;
use squin::emit::ppvm::{self, PpvmError};

/// Flip `r[k]` for each `k` in `0..2` of a 3-qubit register, then measure the register.
///
/// The loop index is known only at run time, so the taken qubit needs the register table.
const FLIP_TWO: &str = "
    %n = constant 3 -> u64;
    %two = constant 2 -> u64;
    %zero = constant 0 -> u64;
    %one = constant 1 -> u64;
    %r0 = alloc_register(3) -> Array[Qubit; 3];
    %r3 = for %zero..%two step %one (%r0) do digraph ^body(%k: u64, %r: Array[Qubit; 3]) {
      %r2_hole, %a0 = array.take(%r, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
      %a1 = x %a0;
      %r2 = array.set(%r2_hole, %k, %a1):Array[Qubit; 3] -> Array[Qubit; 3];
      yield %r2;
    } -> Array[Qubit; 3];
    %bits = measure_register Z %r3 -> Array[Bool; 3];
    %done = constant 0 -> Int; yield %done;";

/// Flip `r[k]` three times in an inner loop for each `k` in `0..2`, then measure the register.
///
/// The inner loop carries a qubit whose index is known only at run time.
/// The capture `%m` is the end of the range of the inner loop.
const NESTED: &str = "
    %n = constant 3 -> u64;
    %two = constant 2 -> u64;
    %zero = constant 0 -> u64;
    %one = constant 1 -> u64;
    %r0 = alloc_register(3) -> Array[Qubit; 3];
    %r3 = for %zero..%two step %one (%r0, %n) do digraph ^outer(%k: u64, %r: Array[Qubit; 3]) capture(%m: u64) {
      %hole, %a0 = array.take(%r, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
      %start = constant 0 -> u64;
      %step = constant 1 -> u64;
      %a2 = for %start..%m step %step (%a0) do digraph ^inner(%j: u64, %w: Qubit) {
        %w2 = x %w;
        yield %w2;
      } -> Qubit;
      %r2 = array.set(%hole, %k, %a2):Array[Qubit; 3] -> Array[Qubit; 3];
      yield %r2;
    } -> Array[Qubit; 3];
    %bits = measure_register Z %r3 -> Array[Bool; 3];
    %done = constant 0 -> Int; yield %done;";

/// Flip `r[k]` once if `k` is 0 and twice in total otherwise, for each `k` in `0..3`.
///
/// An `if` arm flips the taken qubit when `k` is 0, and a gate after the `if`
/// flips its result. So `r[0]` ends in 0, and the other elements end in 1.
const BRANCHED: &str = "
    %n = constant 3 -> u64;
    %zero = constant 0 -> u64;
    %one = constant 1 -> u64;
    %r0 = alloc_register(3) -> Array[Qubit; 3];
    %r3 = for %zero..%n step %one (%r0) do digraph ^body(%k: u64, %r: Array[Qubit; 3]) {
      %origin = constant 0 -> u64;
      %first = eq %k, %origin -> Bool;
      %hole, %a0 = array.take(%r, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
      %a1 = if %first (%a0) then digraph ^yes(%t: Qubit) {
        %t2 = x %t;
        yield %t2;
      } else digraph ^no(%e: Qubit) {
        yield %e;
      } -> Qubit;
      %a2 = x %a1;
      %r2 = array.set(%hole, %k, %a2):Array[Qubit; 3] -> Array[Qubit; 3];
      yield %r2;
    } -> Array[Qubit; 3];
    %bits = measure_register Z %r3 -> Array[Bool; 3];
    %done = constant 0 -> Int; yield %done;";

/// Emit the kernel `body` and return its instructions without comments.
fn emit(body: &str) -> Result<String, PpvmError> {
    ppvm::emit(&common::kernel("", body), "kernel", "main").map(|text| common::instructions(&text))
}

#[cfg(feature = "ppvm")]
mod bytecode;
mod text;
