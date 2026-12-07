//! Write the statements of the tensor dialect.
//!
//! A classical tensor has one slot for each element, and a statement on it
//! writes no instruction. An element at a known index shares the slot of the
//! tensor. `tensor.update` writes the instructions of its graph once.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use super::unsupported;
use crate::analysis::address::Address;
use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::tensor::{Get, Len, New, Offset, Set, TensorUpdate};
use crate::ir::query;

/// Return the position that `index` names in a tensor of `count` elements.
///
/// ppvm has no indexed slot access, so the address analysis must know the index.
fn position(emitter: &PpvmEmitter<'_>, index: SSAValue, count: usize) -> Result<usize, PpvmError> {
    let Address::Int(index) = emitter.addresses.of(index) else {
        return Err(unsupported(
            "a tensor index that the analysis does not know",
        ));
    };
    usize::try_from(index)
        .ok()
        .filter(|position| *position < count)
        .ok_or_else(|| unsupported("a tensor index past the end"))
}

/// Let the new tensor use the slots of its values in order.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for New {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let slots = self.values.iter().map(|value| emitter.slots_of(*value));
        let slots = slots.collect::<Result<Vec<_>, _>>()?.concat();
        emitter.set(self.tensor.into(), slots)
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Get {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let slots = emitter.slots_of(self.tensor)?;
        let at = position(emitter, self.index, slots.len())?;
        emitter.set(self.element.into(), vec![slots[at]])
    }
}

/// Let the new tensor use the slots of the old one, with the slot of the value at the index.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Set {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let mut slots = emitter.slots_of(self.tensor)?;
        let at = position(emitter, self.index, slots.len())?;
        slots[at] = emitter.slots_of(self.value)?[0];
        emitter.set(self.tensor_out.into(), slots)
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Len {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let count = emitter.slots_of(self.tensor)?.len();
        emitter.line(format!("cpu::cpu.const i64, {count}"));
        emitter.result(self.length.into())
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Offset {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        if let Address::Int(offset) = emitter.addresses.of(self.result) {
            emitter.line(format!("cpu::cpu.const i64, {offset}"));
            return emitter.result(self.result.into());
        }
        let limit = self
            .shape
            .index_limit()
            .ok_or_else(|| unsupported("a tensor offset with unknown dimensions"))?;
        let invalid = emitter.label();
        let done = emitter.label();
        for (index, dim) in self.indices.iter().zip(self.shape.dimensions()) {
            for (bound, compare) in [(String::from("0"), "ge"), (dim.to_string(), "lt")] {
                let next = emitter.label();
                emitter.load(*index)?;
                emitter.line(format!("cpu::cpu.const i64, {bound}"));
                emitter.line(format!("cpu::cpu.{compare} i64"));
                emitter.line(format!("cpu::cpu.cond_br {next}, {invalid}"));
                emitter.line(format!("cpu::cpu.label {next}"));
            }
        }
        emitter.line("cpu::cpu.const i64, 0".to_string());
        for (index, dim) in self.indices.iter().zip(self.shape.dimensions()) {
            emitter.line(format!("cpu::cpu.const i64, {dim}"));
            emitter.line("cpu::cpu.mul i64".to_string());
            emitter.load(*index)?;
            emitter.line("cpu::cpu.add i64".to_string());
        }
        emitter.line(format!("cpu::cpu.br {done}"));
        emitter.line(format!("cpu::cpu.label {invalid}"));
        emitter.line(format!("cpu::cpu.const i64, {limit}"));
        emitter.line(format!("cpu::cpu.label {done}"));
        emitter.result(self.result.into())
    }
}

/// Run the graph once. Each extra port shares the slots of its input, and each extra result shares the slots of its yield.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for TensorUpdate {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let indices =
            crate::emit::tensor_offsets(self, emitter.addresses).map_err(PpvmError::Unsupported)?;
        let ports = query::ports(emitter.program, self.body);
        let count = indices.len();
        for (port, input) in ports.iter().skip(count).zip(&self.inputs) {
            emitter.alias(*port, *input)?;
        }
        if self.tensor.expect_info(emitter.program).ty().is_linear() {
            emitter.graph(self.body)?;
            return extra_results(self, emitter);
        }
        let mut slots = emitter.slots_of(self.tensor)?;
        if indices.iter().any(|&index| index >= slots.len()) {
            return Err(unsupported("an index outside the stored tensor"));
        }
        for (port, &index) in ports.into_iter().zip(&indices) {
            emitter.set(port, vec![slots[index]])?;
        }
        emitter.graph(self.body)?;
        for (value, index) in query::yields(emitter.program, self.body)
            .into_iter()
            .zip(indices)
        {
            slots[index] = emitter.slots_of(value)?[0];
        }
        emitter.set(self.result.into(), slots)?;
        extra_results(self, emitter)
    }
}

/// Let each extra result of `update` share the slots of the yield after the cell yields.
fn extra_results(update: &TensorUpdate, emitter: &mut PpvmEmitter<'_>) -> Result<(), PpvmError> {
    let yields = query::yields(emitter.program, update.body);
    let count = yields.len() - update.outputs.len().min(yields.len());
    for (output, value) in update.outputs.iter().zip(&yields[count..]) {
        emitter.alias((*output).into(), *value)?;
    }
    Ok(())
}
