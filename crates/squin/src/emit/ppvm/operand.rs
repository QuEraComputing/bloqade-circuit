//! Name the qubit that a circuit instruction acts on.
//!
//! The address analysis fixes the qubit of most `Qubit` values, so the
//! emitter pushes that index as a constant. The result of an `array.take` at
//! an index known only at run time has its qubit index in a `u64` slot.

use kirin::prelude::*;

use super::PpvmEmitter;
use super::PpvmError;
use super::locals::Kind;
use crate::ir::traits::Threads;

/// Name one qubit operand of a circuit instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Operand {
    /// The address analysis fixes the qubit index.
    Fixed(u32),
    /// The `u64` slot with this number holds the qubit index at run time.
    Stored(u32),
}

impl PpvmEmitter<'_> {
    /// Return the operand that names the qubit of the `Qubit` value `qubit`.
    pub(super) fn operand(&self, qubit: SSAValue) -> Result<Operand, PpvmError> {
        match self.qubits.index(qubit) {
            Ok(index) => Ok(Operand::Fixed(index)),
            Err(unknown) => match self.env.read(self.index, qubit)?.as_deref() {
                Some(&[(slot, Kind::U64)]) => Ok(Operand::Stored(slot)),
                _ => Err(unknown.into()),
            },
        }
    }

    /// Return the operand of each qubit that `statement` acts on, in operand order.
    pub(super) fn operands(&self, statement: &impl Threads) -> Result<Vec<Operand>, PpvmError> {
        let threads = statement.threads();
        threads
            .iter()
            .map(|(qubit, _)| self.operand(*qubit))
            .collect()
    }

    /// Push the qubit index of `operand` onto the CPU stack.
    pub(super) fn push(&mut self, operand: Operand) {
        match operand {
            Operand::Fixed(index) => self.line(format!("cpu::cpu.const u64, {index}")),
            Operand::Stored(slot) => self.line(format!("cpu::cpu.load u64, {slot}")),
        }
    }

    /// Let each `Qubit` result of `statement` keep the slot of the operand that it continues.
    ///
    /// A `Qubit` value with a fixed qubit has no slot, so this only matters
    /// for a qubit that an `array.take` at a run-time index moved out.
    pub(super) fn continue_qubits(&mut self, statement: &impl Threads) -> Result<(), PpvmError> {
        for (qubit, qubit_out) in statement.threads() {
            self.alias(qubit_out.into(), qubit)?;
        }
        Ok(())
    }
}
