//! Write the register statements.
//!
//! ppvm names every qubit by a fixed index, and the address analysis gives
//! each register element its index. So only allocation, measurement and the
//! length write instructions. A regrouping of elements writes nothing.

use crate::emit::ppvm::locals::Kind;
use kirin_interpreter::dialect::Interpretable;

use crate::emit::ppvm::operand::Operand;
use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::register::*;

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for AllocRegister {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.allocate(self.register.into())
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for FreeRegister {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        Ok(emitter.qubits.free(self.register)?)
    }
}

/// Measure each qubit of the register, store each outcome in its own slot, and free the qubits.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for MeasureRegister {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let qubits = emitter.qubits.indices_of(self.register)?;
        let mut slots = Vec::with_capacity(qubits.len());
        for qubit in qubits {
            let slot = emitter.fresh_slot(Kind::Bool);
            emitter.measure(self.basis, Operand::Fixed(qubit), slot);
            slots.push(slot);
        }
        emitter.set(self.results.into(), slots)?;
        Ok(emitter.qubits.free(self.register)?)
    }
}

/// Write the length of the register, which the address analysis knows, as a constant.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for LengthOf {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let length = emitter.qubits.indices_of(self.register)?.len();
        emitter.line(format!("cpu::cpu.const u64, {length}"));
        emitter.result(self.length.into())
    }
}

/// Write nothing for a statement that only regroups qubits.
macro_rules! regroup {
    ($($statement:ident),+) => {$(
        impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for $statement {
            fn interpret(&self, _emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
                Ok(())
            }
        }
    )+};
}

regroup!(Pack, Split, Join);
