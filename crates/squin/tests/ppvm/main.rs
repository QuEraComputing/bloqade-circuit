//! Check the ppvm emitter: its `.sst` text, its bytecode, and the behavior of that bytecode.
//!
//! The tests behind the `ppvm` feature encode each program with ppvm's own
//! encoder. They also run the program on ppvm, so a wrong branch or a wrong
//! qubit index shows as a wrong outcome.

#[path = "../common/mod.rs"]
mod common;

use squin::emit::ppvm::{self, PpvmError};

/// Prepare a Bell pair on two qubits and measure both.
const BELL: &str = "
    %a0 = alloc;
    %b0 = alloc;
    %a2 = h %a0;
    %a3, %b2 = cx %a2, %b0;
    %a4, %ra = measure %a3;
    %b3, %rb = measure %b2;
    free %a4;
    free %b3;
    %n = constant 0 -> Int;
    yield %n;";

/// Flip a qubit, measure it, and flip a second qubit when the first reads one.
const CORRECTION: &str = "
    %a0 = alloc;
    %b0 = alloc;
    %a2 = x %a0;
    %a3, %m = measure %a2;
    %one = is_one %m;
    %b1 = if %one (%b0) then digraph ^fix(%t: Wire) {
      %t1 = x %t;
      yield %t1;
    } else digraph ^keep(%e: Wire) {
      yield %e;
    } -> Wire;
    %b2, %mb = measure %b1;
    free %a3;
    free %b2;
    %n = constant 0 -> Int;
    yield %n;";

/// Measure `h` on a fresh ancilla until it reads one.
const UNTIL_ONE: &str = "
    %d0 = alloc;
    %d1 = while (%d0) do digraph ^attempt(%d: Wire) {
      %anc = alloc;
      %p1 = h %anc;
      %p2, %ok = measure %p1;
      free %p2;
      %done = is_one %ok;
      yield %done, %d;
    } -> Wire;
    free %d1;
    %n = constant 0 -> Int;
    yield %n;";

/// Flip one qubit three times in a counted loop, then measure it.
const THREE_FLIPS: &str = "
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %three = constant 3 -> Int;
    %q0 = alloc;
    %q1 = for %zero..%three step %one (%q0) do digraph ^body(%i: Int, %q: Wire) {
      %q2 = x %q;
      yield %q2;
    } -> Wire;
    %q3, %m = measure %q1;
    free %q3;
    %n = constant 0 -> Int;
    yield %n;";

/// Emit the kernel `body` and return its instructions without comments.
fn emit(body: &str) -> Result<String, PpvmError> {
    ppvm::emit(&common::kernel("", body), "kernel", "main").map(|text| common::instructions(&text))
}

#[cfg(feature = "ppvm")]
mod bytecode;
mod text;
