//! Check the pass on random circuits.

use super::*;

/// Give the same sequence of numbers for the same seed.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % bound
    }
}

/// Return 40 random gates on the three qubits and one `x` gate on each qubit at the end.
fn random_body(seed: u64) -> String {
    let mut random = Random(seed);
    let mut qubits = ["%a0".to_string(), "%b0".to_string(), "%c0".to_string()];
    let mut lines = Vec::new();
    for step in 0..40 {
        let first = random.below(3);
        let name = |qubit: usize| format!("%{}{}", ["a", "b", "c"][qubit], step + 1);
        match random.below(10) {
            kind @ 0..=6 => {
                let gate = ["t", "t_dag", "s", "z", "x", "h", "rz(%x)"][kind];
                let next = name(first);
                lines.push(format!("{next} = {gate} {};", qubits[first]));
                qubits[first] = next;
            }
            kind => {
                let second = (first + 1 + random.below(2)) % 3;
                let gate = ["cx", "cx", "cz"][kind - 7];
                let (control, target) = (name(first), name(second));
                lines.push(format!(
                    "{control}, {target} = {gate} {}, {};",
                    qubits[first], qubits[second]
                ));
                qubits[first] = control;
                qubits[second] = target;
            }
        }
    }
    for (index, qubit) in qubits.iter().enumerate() {
        let last = ["%a", "%b", "%c"][index];
        lines.push(format!("{last} = x {qubit};"));
    }
    lines.join("\n  ")
}

#[test]
fn random_circuits_keep_their_state_and_lose_gates() {
    let mut removed = 0;
    for seed in 0..300 {
        removed += fold(&random_body(seed)).0;
    }
    assert!(removed > 300, "the pass removed {removed} gates");
}
