//! Check which phase gates the pass merges and which it keeps.

use super::*;

#[test]
fn two_t_gates_across_a_cx_pair_merge_into_one_s_gate() {
    let (removed, text) = fold(
        "%b1 = t %b0;
          %a1, %b2 = cx %a0, %b1;
          %a2, %b3 = cx %a1, %b2;
          %b = t %b3;
          %a = x %a2;
          %c = x %c0;",
    );
    assert_eq!(removed, 1);
    assert_eq!((count(&text, "t"), count(&text, "s")), (0, 1), "{text}");
}

#[test]
fn a_t_gate_on_the_negated_parity_cancels_a_t_gate() {
    let (removed, text) = fold(
        "%a1 = t %a0;
          %a2 = x %a1;
          %a = t %a2;
          %b = x %b0;
          %c = x %c0;",
    );
    assert_eq!(removed, 2);
    assert_eq!(count(&text, "t"), 0, "{text}");
}

#[test]
fn t_gates_on_the_parity_of_two_qubits_merge() {
    let (removed, text) = fold(
        "%a1, %b1 = cx %a0, %b0;
          %b2 = t %b1;
          %b3, %c1 = cx %b2, %c0;
          %c2, %b4 = cx %c1, %b3;
          %b5, %c3 = cx %b4, %c2;
          %c4 = t %c3;
          %a = x %a1;
          %b = x %b5;
          %c = x %c4;",
    );
    assert_eq!(removed, 1);
    assert_eq!((count(&text, "t"), count(&text, "s")), (0, 1), "{text}");
}

#[test]
fn a_hadamard_between_two_t_gates_keeps_both() {
    let (removed, text) = fold(
        "%a1 = t %a0;
          %a2 = h %a1;
          %a = t %a2;
          %b = x %b0;
          %c = x %c0;",
    );
    assert_eq!(removed, 0);
    assert_eq!(count(&text, "t"), 2, "{text}");
}

#[test]
fn rotations_on_one_parity_merge_into_one_rotation_with_the_signed_sum() {
    let (removed, text) = fold(
        "%a1 = rz(%x) %a0;
          %a2, %b1 = cx %a1, %b0;
          %a3 = x %a2;
          %a = rz(%y) %a3;
          %b = x %b1;
          %c = x %c0;",
    );
    assert_eq!(removed, 1);
    assert_eq!(count(&text, "rz"), 1, "{text}");
    assert_eq!(count(&text, "neg"), 1, "{text}");
}

#[test]
fn a_measurement_ends_the_groups() {
    let (removed, _) = fold(
        "          %a1 = t %a0;
          %bit = measure Z %a1;
          %a2 = alloc;
          %a = t %a2;
          %b = x %b0;
          %c = x %c0;
",
    );
    assert_eq!(removed, 0);
}
