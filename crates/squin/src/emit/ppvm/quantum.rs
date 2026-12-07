//! Write the circuit instructions that gates, allocations and measurements share.

use kirin::prelude::*;

use super::PpvmEmitter;
use super::PpvmError;
use super::locals::Local;
use super::operand::Operand;
use crate::ir::traits::Threads;

impl PpvmEmitter<'_> {
    /// Write the circuit instruction `name` for `gate`.
    ///
    /// ppvm pops the angles first and the qubits after them, so the emitter
    /// pushes each qubit index and then each angle. A squin angle is in
    /// turns, and ppvm rotates by `exp(-i θ/2 · P)` with θ in radians. So the
    /// emitter multiplies each angle by `tau` on the CPU stack.
    pub(super) fn gate(
        &mut self,
        gate: &impl Threads,
        name: &str,
        angles: &[SSAValue],
    ) -> Result<(), PpvmError> {
        for operand in self.operands(gate)? {
            self.push(operand);
        }
        for angle in angles {
            self.load(*angle)?;
            self.line(format!("cpu::cpu.const f64, {:?}", std::f64::consts::TAU));
            self.line("cpu::cpu.mul f64".to_string());
        }
        self.line(format!("circuit::circuit.{name}"));
        self.continue_wires(gate)
    }

    /// Push each qubit operand of `channel`, then each probability, and run the noise instruction `name`.
    pub(super) fn channel(
        &mut self,
        channel: &impl Threads,
        name: &str,
        probabilities: &[SSAValue],
    ) -> Result<(), PpvmError> {
        for operand in self.operands(channel)? {
            self.push(operand);
        }
        for probability in probabilities {
            self.load(*probability)?;
        }
        self.line(format!("circuit::circuit.{name}"));
        self.continue_wires(channel)
    }

    /// Write ppvm's `correlatedloss` on the two qubits of `channel` with the probabilities `p`, 0 and `p`.
    pub(super) fn correlated_loss(
        &mut self,
        channel: &impl Threads,
        p: SSAValue,
    ) -> Result<(), PpvmError> {
        for operand in self.operands(channel)? {
            self.push(operand);
        }
        self.load(p)?;
        self.line("cpu::cpu.const f64, 0.0".to_string());
        self.load(p)?;
        self.line("circuit::circuit.correlatedloss".to_string());
        self.continue_wires(channel)
    }

    /// Run the rotation `name` on `qubit` by the sum of each value times its factor, in turns.
    ///
    /// A term `(a, -1.0)` stands for the angle `-a`. The emitter multiplies
    /// each term by `tau`, because ppvm reads radians.
    pub(super) fn rotation(
        &mut self,
        name: &str,
        qubit: Operand,
        terms: &[(SSAValue, f64)],
    ) -> Result<(), PpvmError> {
        self.push(qubit);
        for (index, (value, factor)) in terms.iter().enumerate() {
            self.load(*value)?;
            let scale = factor * std::f64::consts::TAU;
            self.line(format!("cpu::cpu.const f64, {scale:?}"));
            self.line("cpu::cpu.mul f64".to_string());
            if index > 0 {
                self.line("cpu::cpu.add f64".to_string());
            }
        }
        self.line(format!("circuit::circuit.{name}"));
        Ok(())
    }

    /// Push each qubit operand and run the circuit instruction `name`.
    pub(super) fn qubit_instruction(&mut self, name: &str, qubits: &[Operand]) {
        for qubit in qubits {
            self.push(*qubit);
        }
        self.line(format!("circuit::circuit.{name}"));
    }

    /// Give an index to each qubit of `value`, and reset a qubit that can hold a state.
    ///
    /// A reused index holds the state of a freed qubit. In a loop, a fresh
    /// index holds the state of the previous run.
    pub(super) fn allocate(&mut self, value: SSAValue) -> Result<(), PpvmError> {
        for (index, reused) in self.qubits.allocate(value)? {
            if reused || self.loops > 0 {
                self.qubit_instruction("reset", &[Operand::Fixed(index)]);
            }
        }
        Ok(())
    }

    /// Measure the qubit `qubit` and store the outcome in `slot`.
    pub(super) fn measure(&mut self, qubit: Operand, slot: Local) {
        self.qubit_instruction("measure", &[qubit]);
        self.store_into(&[slot]);
    }
}
