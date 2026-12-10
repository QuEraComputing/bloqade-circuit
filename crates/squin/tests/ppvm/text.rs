//! Check the `.sst` text that the ppvm emitter writes.

use super::*;

#[test]
fn each_statement_marks_its_first_instruction() {
    let text = ppvm::emit(&common::kernel("", BELL), "kernel", "main").unwrap();
    assert!(text.contains("circuit::circuit.h\n"), "{text}");
    let marked = text
        .lines()
        .find(|line| line.contains("// %a2 = h %a0"))
        .unwrap();
    assert_eq!(
        marked.split("//").next().unwrap().trim(),
        "cpu::cpu.const u64, 0"
    );
    assert!(text.contains("// %a3, %b2 = cx %a2, %b0"), "{text}");
    // The emitter writes the return after the kernel graph, so no statement marks it.
    assert!(text.ends_with("    cpu::cpu.ret 0\n}\n"), "{text}");
}

#[test]
fn a_bell_kernel_emits_its_gates_on_two_qubits() {
    let text = emit(BELL).unwrap();
    assert!(text.starts_with("device circuit.n_qubits 2;"), "{text}");
    for expected in [
        "cpu::cpu.const u64, 0\n    circuit::circuit.h",
        "cpu::cpu.const u64, 0\n    cpu::cpu.const u64, 1\n    circuit::circuit.cnot",
        "circuit::circuit.measure\n    cpu::cpu.const u32, 1\n    cpu::cpu.eq u32\n    cpu::cpu.store bool,",
        "cpu::cpu.ret 0",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
}

#[test]
fn an_if_becomes_a_conditional_branch() {
    let text = emit(CORRECTION).unwrap();
    assert!(
        text.contains("cpu::cpu.const u32, 1\n    cpu::cpu.eq u32"),
        "{text}"
    );
    assert!(text.contains("cpu::cpu.cond_br @l0, @l1"), "{text}");
}

#[test]
fn a_while_loop_branches_back_until_its_flag_holds() {
    let text = emit(UNTIL_ONE).unwrap();
    assert!(text.contains("cpu::cpu.label @l0"), "{text}");
    assert!(text.contains("cpu::cpu.cond_br @l1, @l0"), "{text}");
    // The ancilla index holds the state of the previous run, so each run resets it.
    assert!(text.contains("circuit::circuit.reset"), "{text}");
}

#[test]
fn a_counted_loop_compares_its_index_with_the_end() {
    let text = emit(THREE_FLIPS).unwrap();
    assert!(text.contains("cpu::cpu.lt i64"), "{text}");
    assert!(text.contains("cpu::cpu.add i64"), "{text}");
}

#[test]
fn a_cy_gate_becomes_a_cnot_between_phase_gates() {
    let body = "%c0 = alloc;
                %t0 = alloc;
                %c1, %t1 = cy %c0, %t0;
                free %c1;
                free %t1;
                %n = constant 0 -> Int;
                yield %n;";
    let text = emit(body).unwrap();
    let order = ["circuit.s_adj", "circuit.cnot", "circuit.s\n"];
    let positions: Vec<usize> = order.iter().map(|name| text.find(name).unwrap()).collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
}

#[test]
fn an_invalid_program_is_an_error() {
    let body = "%a0 = alloc;
                %n = constant 0 -> Int;
                yield %n;";
    assert!(matches!(emit(body), Err(PpvmError::Invalid(_))));
}
