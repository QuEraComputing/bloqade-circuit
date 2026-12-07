//! Simulate a kernel as a state vector, so the tests can compare its state before and after the pass.

use std::f64::consts::PI;

use super::*;
use common::Applied;

/// Hold one complex number as its real part and its imaginary part.
#[derive(Clone, Copy, Debug)]
pub(super) struct Complex(f64, f64);

impl Complex {
    fn times(self, other: Complex) -> Complex {
        Complex(
            self.0 * other.0 - self.1 * other.1,
            self.0 * other.1 + self.1 * other.0,
        )
    }

    fn plus(self, other: Complex) -> Complex {
        Complex(self.0 + other.0, self.1 + other.1)
    }

    /// Return the number of length 1 at the angle `angle` in radians.
    fn phase(angle: f64) -> Complex {
        Complex(angle.cos(), angle.sin())
    }

    fn size(self) -> f64 {
        self.0.hypot(self.1)
    }
}

const ZERO: Complex = Complex(0.0, 0.0);
const ONE: Complex = Complex(1.0, 0.0);

/// Simulate the state vector of the qubits of a kernel.
///
/// Bit `k` of an index of `state` is the value of qubit `k`.
struct Simulator {
    state: Vec<Complex>,
}

impl Simulator {
    fn new(qubits: u32) -> Self {
        let mut state = vec![ZERO; 1 << qubits];
        state[0] = ONE;
        Self { state }
    }

    /// Apply the 2 by 2 matrix `m` to `target` on each index where `control` is 1.
    fn apply(&mut self, m: [[Complex; 2]; 2], target: u32, control: Option<u32>) {
        let bit = 1 << target;
        for index in 0..self.state.len() {
            let controlled = control.is_none_or(|control| index & (1 << control) != 0);
            if index & bit != 0 || !controlled {
                continue;
            }
            let (zero, one) = (self.state[index], self.state[index | bit]);
            self.state[index] = m[0][0].times(zero).plus(m[0][1].times(one));
            self.state[index | bit] = m[1][0].times(zero).plus(m[1][1].times(one));
        }
    }

    fn gate(&mut self, applied: &Applied) {
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let x = [[ZERO, ONE], [ONE, ZERO]];
        let m = match applied.gate.as_str() {
            "X" | "CX" => x,
            "Z" | "CZ" => phase(0.5),
            "H" => [
                [Complex(h, 0.0), Complex(h, 0.0)],
                [Complex(h, 0.0), Complex(-h, 0.0)],
            ],
            "S" => phase(0.25),
            "SDag" => phase(-0.25),
            "T" => phase(0.125),
            "TDag" => phase(-0.125),
            "Rz" => {
                let half = PI * applied.angles[0];
                [[Complex::phase(-half), ZERO], [ZERO, Complex::phase(half)]]
            }
            other => panic!("the test simulator has no gate {other}"),
        };
        match applied.qubits[..] {
            [target] => self.apply(m, target, None),
            [control, target] => self.apply(m, target, Some(control)),
            _ => unreachable!("the test gates act on one or two qubits"),
        }
    }
}

/// Return the diagonal matrix with the phase `turns` on the one state.
fn phase(turns: f64) -> [[Complex; 2]; 2] {
    [[ONE, ZERO], [ZERO, Complex::phase(2.0 * PI * turns)]]
}

/// Check that the two states are equal up to one global phase.
pub(super) fn same_up_to_phase(left: &[Complex], right: &[Complex]) -> bool {
    let Some(pivot) = (0..left.len()).max_by(|a, b| left[*a].size().total_cmp(&left[*b].size()))
    else {
        return true;
    };
    let (a, b) = (left[pivot], right[pivot]);
    let norm = a.0 * a.0 + a.1 * a.1;
    // `ratio` is b divided by a, so right is about ratio times left.
    let ratio = Complex(
        (b.0 * a.0 + b.1 * a.1) / norm,
        (b.1 * a.0 - b.0 * a.1) / norm,
    );
    left.iter().zip(right).all(|(l, r)| {
        let expected = ratio.times(*l);
        (expected.0 - r.0).abs() < 1e-9 && (expected.1 - r.1).abs() < 1e-9
    })
}

pub(super) fn state(pipeline: &Program) -> Vec<Complex> {
    let gates = common::applied(pipeline);
    let qubits = gates
        .iter()
        .flat_map(|gate| gate.qubits.iter())
        .max()
        .map_or(0, |q| q + 1);
    let mut simulator = Simulator::new(qubits);
    for gate in &gates {
        simulator.gate(gate);
    }
    simulator.state
}
