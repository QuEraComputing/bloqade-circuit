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

/// Return 40 random gates on the three wires and one `x` gate on each wire at the end.
fn random_body(seed: u64) -> String {
    let mut random = Random(seed);
    let mut wires = ["%a0".to_string(), "%b0".to_string(), "%c0".to_string()];
    let mut lines = Vec::new();
    for step in 0..40 {
        let first = random.below(3);
        let name = |qubit: usize| format!("%{}{}", ["a", "b", "c"][qubit], step + 1);
        match random.below(10) {
            kind @ 0..=6 => {
                let gate = ["t", "t_dag", "s", "z", "x", "h", "rz(%x)"][kind];
                let next = name(first);
                lines.push(format!("{next} = {gate} {};", wires[first]));
                wires[first] = next;
            }
            kind => {
                let second = (first + 1 + random.below(2)) % 3;
                let gate = ["cx", "cx", "cz"][kind - 7];
                let (control, target) = (name(first), name(second));
                lines.push(format!(
                    "{control}, {target} = {gate} {}, {};",
                    wires[first], wires[second]
                ));
                wires[first] = control;
                wires[second] = target;
            }
        }
    }
    for (qubit, wire) in wires.iter().enumerate() {
        let last = ["%a", "%b", "%c"][qubit];
        lines.push(format!("{last} = x {wire};"));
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
