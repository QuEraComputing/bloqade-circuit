//! Write the statements of the array dialect and the vector dialect.
//!
//! A classical array or vector has one CPU slot for each element, and a
//! statement on it writes no instruction. An element at a known index shares
//! the slot of the array. A qubit array has no slot: the address analysis
//! names the qubit of each element. If only the run time knows the index of
//! an `array.take`, the emitter reads the qubit index from a register table.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use super::unsupported;
use crate::analysis::address::Address;
use crate::emit::ppvm::locals::Kind;
use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::{array, vector};

/// Return the position that `index` names in an array of `count` elements.
///
/// ppvm has no indexed slot access, so the address analysis must know the index.
fn position(emitter: &PpvmEmitter<'_>, index: SSAValue, count: usize) -> Result<usize, PpvmError> {
    let Address::Int(index) = emitter.addresses.of(index) else {
        return Err(unsupported(
            "a classical index that the analysis does not know",
        ));
    };
    usize::try_from(index)
        .ok()
        .filter(|position| *position < count)
        .ok_or_else(|| unsupported("an index past the end of an array"))
}

/// Give the result the slots of `array` with the slot of `value` at `index`.
fn replaced(
    emitter: &mut PpvmEmitter<'_>,
    array: SSAValue,
    index: SSAValue,
    value: SSAValue,
    result: SSAValue,
) -> Result<(), PpvmError> {
    let mut slots = emitter.slots_of(array)?;
    let at = position(emitter, index, slots.len())?;
    slots[at] = emitter.slots_of(value)?[0];
    emitter.set(result, slots)
}

/// Give the result the slot of the element of `container` at `index`.
fn element(
    emitter: &mut PpvmEmitter<'_>,
    container: SSAValue,
    index: SSAValue,
    result: SSAValue,
) -> Result<(), PpvmError> {
    let slots = emitter.slots_of(container)?;
    let at = position(emitter, index, slots.len())?;
    emitter.set(result, vec![slots[at]])
}

/// Let each element of the new array share the slot of the value.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for array::Splat {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let slot = emitter.slots_of(self.value)?[0];
        emitter.set(self.result.into(), vec![slot; self.typ.len])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for array::Get {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        element(emitter, self.vector, self.index, self.result.into())
    }
}

/// Write nothing if the analysis knows the qubit, and read its qubit index from the register table if not.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for array::Take {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        if emitter.qubits.index(self.result.into()).is_ok() {
            return Ok(());
        }
        emitter.qubit_at_run_time(self.vector, self.index, self.result.into())
    }
}

/// Write nothing for a qubit array, and replace the slot at the index for a classical array.
///
/// The register table of a qubit array holds the qubits before the take. So a
/// set at a run-time index must put back the qubit that the take at the same
/// index moved out, and the rule rejects any other qubit.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for array::Set {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        if !self.typ.element.ty().is_linear() {
            return replaced(
                emitter,
                self.vector,
                self.index,
                self.value,
                self.result.into(),
            );
        }
        if matches!(emitter.addresses.of(self.index), Address::Int(_)) {
            return Ok(());
        }
        if crate::emit::ppvm::trace::taken_at(emitter.program, self.value) != Some(self.index) {
            return Err(unsupported(
                "an array.set at a run-time index that puts back another qubit than the array.take at that index",
            ));
        }
        Ok(())
    }
}

/// Compute the `and` of each pair of elements with one CPU instruction each.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for array::And {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let (lhs, rhs) = (emitter.slots_of(self.lhs)?, emitter.slots_of(self.rhs)?);
        let mut slots = Vec::with_capacity(lhs.len());
        for (left, right) in lhs.iter().zip(&rhs) {
            for (slot, kind) in [left, right] {
                emitter.line(format!("cpu::cpu.load {kind}, {slot}"));
            }
            emitter.line("cpu::cpu.and".to_string());
            let slot = emitter.fresh_slot(Kind::Bool);
            emitter.store_into(&[slot]);
            slots.push(slot);
        }
        emitter.set(self.result.into(), slots)
    }
}

/// Let the new vector use the slots of its values in order.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for vector::New {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let slots = self.values.iter().map(|value| emitter.slots_of(*value));
        let slots = slots.collect::<Result<Vec<_>, _>>()?.concat();
        emitter.set(self.result.into(), slots)
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for vector::Get {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        element(emitter, self.vector, self.index, self.result.into())
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for vector::Set {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        replaced(
            emitter,
            self.vector,
            self.index,
            self.value,
            self.result.into(),
        )
    }
}

/// Write the number of slots of the vector as a constant.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for vector::Len {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let count = emitter.slots_of(self.vector)?.len();
        let kind = emitter.kind(self.result.into())?;
        emitter.line(format!("cpu::cpu.const {kind}, {count}"));
        emitter.result(self.result.into())
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for vector::ToMask {
    fn interpret(&self, _emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        Err(unsupported("vector.to_mask"))
    }
}
