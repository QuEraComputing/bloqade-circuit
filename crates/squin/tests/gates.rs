//! Check the `swap`, `ccz` and `phased_xz` gates in the parser, the verifier, the rewrites and ppvm.

mod common;

use kirin::prelude::*;
use squin::rewrite::passes;
use squin::{SquinStage, verify};

/// Return a kernel body that prepares three qubits, runs `gates`, and measures the qubits in order.
///
/// A qubit whose flag in `flips` is true gets an `x` gate. The other qubits
/// get two `h` gates, which leave them in the zero state. `gates` reads the
/// wires `%a0`, `%b0` and `%c0`, and it must end with the wires `%a8`, `%b8` and `%c8`.
fn kernel(flips: [bool; 3], gates: &str) -> String {
    let mut body = String::from("%a = alloc; %b = alloc; %c = alloc;\n");
    for (flip, name) in flips.iter().zip(["a", "b", "c"]) {
        match flip {
            true => body.push_str(&format!("%{name}0 = x %{name};\n")),
            false => body.push_str(&format!("%{name}h = h %{name}; %{name}0 = h %{name}h;\n")),
        }
    }
    body.push_str(gates);
    body.push_str(
        "\n%a9, %ma = measure %a8; %b9, %mb = measure %b8; %c9, %mc = measure %c8;
         free %a9; free %b9; free %c9;
         %n = constant 0 -> Int; yield %n;",
    );
    body
}

#[test]
fn the_three_gates_print_and_parse_back() {
    let body = "%a = alloc; %b = alloc; %c = alloc;
        %x = constant 0.25 -> Float; %z = constant 0.5 -> Float; %p = constant 0.125 -> Float;
        %a1, %b1 = swap %a, %b;
        %a2, %b2, %c1 = ccz %a1, %b1, %c;
        %a3 = phased_xz(%x, %z, %p) %a2;
        free %a3; free %b2; free %c1;
        %n = constant 0 -> Int; yield %n;";
    let printed = common::kernel("", body).sprint();
    assert!(printed.contains("%a1, %b1 = swap %a, %b;"), "{printed}");
    assert!(
        printed.contains("%a2, %b2, %c1 = ccz %a1, %b1, %c;"),
        "{printed}"
    );
    assert!(
        printed.contains("%a3 = phased_xz (%x, %z, %p) %a2;"),
        "{printed}"
    );
    let reparsed = common::check(&printed).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(reparsed.sprint(), printed);
}

#[test]
fn two_swaps_and_two_cczs_cancel() {
    for gates in [
        "%a1, %b1 = swap %a0, %b0; %a8, %b8 = swap %a1, %b1; %c8 = z %c0;",
        "%a1, %b1, %c1 = ccz %a0, %b0, %c0; %a8, %b8, %c8 = ccz %a1, %b1, %c1;",
    ] {
        let mut pipeline = common::kernel("", &kernel([true, false, true], gates));
        let stage = pipeline.stage_by_name("kernel").unwrap();
        assert!(passes::simplify(&mut pipeline, stage).unwrap() > 0);
        let text = pipeline.sprint();
        assert!(!text.contains("swap") && !text.contains("ccz"), "{text}");
        verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap()).unwrap();
    }
}

#[test]
fn the_emitter_writes_swap_as_three_cnots() {
    let gates = "%a8, %b8 = swap %a0, %b0; %c8 = z %c0;";
    let program = common::kernel("", &kernel([true, false, false], gates));
    let written = common::gates(&program);
    assert!(
        written.contains("cnot 0 1\ncnot 1 0\ncnot 0 1\n"),
        "{written}"
    );
}

#[cfg(feature = "ppvm")]
mod ppvm {
    use super::*;
    use ppvm_vihaco::measurements::MeasurementOutcome::{self, One, Zero};

    fn bit(flag: bool) -> MeasurementOutcome {
        if flag { One } else { Zero }
    }

    #[test]
    fn swap_moves_the_state_of_each_qubit() {
        let gates = "%a8, %b8 = swap %a0, %b0; %c8 = z %c0;";
        let program = common::kernel("", &kernel([true, false, false], gates));
        assert_eq!(common::ppvm::run(&program), [Zero, One, Zero]);
    }

    #[test]
    fn ccz_between_two_hadamards_is_a_toffoli_gate() {
        let gates = "%c1 = h %c0; %a8, %b8, %c2 = ccz %a0, %b0, %c1; %c8 = h %c2;";
        for input in 0..8u8 {
            let flips = [input & 4 != 0, input & 2 != 0, input & 1 != 0];
            let program = common::kernel("", &kernel(flips, gates));
            let target = flips[2] ^ (flips[0] && flips[1]);
            let expected = [bit(flips[0]), bit(flips[1]), bit(target)];
            assert_eq!(common::ppvm::run(&program), expected, "input {flips:?}");
        }
    }

    #[test]
    fn phased_xz_with_half_a_turn_of_x_flips_the_qubit() {
        let gates = "%x = constant 0.5 -> Float; %z = constant 0.25 -> Float;
            %p = constant 0.125 -> Float;
            %a8 = phased_xz(%x, %z, %p) %a0; %b8 = z %b0; %c8 = z %c0;";
        let program = common::kernel("", &kernel([false, false, false], gates));
        assert_eq!(common::ppvm::run(&program), [One, Zero, Zero]);
    }
}
