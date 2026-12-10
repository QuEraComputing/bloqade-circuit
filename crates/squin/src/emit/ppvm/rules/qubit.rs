//! Write the qubit statements: allocation, freeing, measurement and reset.

use kirin_interpreter::dialect::Interpretable;

use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::qubit::{Alloc, Free, Measure, Reset};

/// Give the new qubit a qubit index, and reset that qubit if it can hold a state.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Alloc {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.allocate(self.qubit.into())
    }
}

/// Return the qubit index of the freed qubit to the pool.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Free {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        Ok(emitter.qubits.free(self.qubit)?)
    }
}

/// Measure the qubit, store the `u32` outcome in the slot of the result, and free the qubit.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Measure {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let qubit = emitter.operand(self.qubit)?;
        let slot = emitter.define(self.result.into())?[0];
        emitter.measure(self.basis, qubit, slot);
        Ok(emitter.qubits.free(self.qubit)?)
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Reset {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let qubit = emitter.operand(self.qubit)?;
        emitter.qubit_instruction("reset", &[qubit]);
        emitter.continue_qubits(self)
    }
}
