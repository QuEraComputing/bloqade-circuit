//! Give the array and vector statements their forward rules.
//!
//! The rules track qubit arrays only. A classical array or vector gets a
//! value that the domain does not track.

use kirin_interpreter::dialect::{
    ForwardEval, Interpretable, SparseForwardEffect, SparseForwardInterp,
};

use crate::analysis::QuantumValue;
use crate::ir::dialects::{array, vector};

untracked!(
    array::Splat => result,
    array::Get => result,
    array::And => result,
    vector::New => result,
    vector::ToMask => result,
    vector::Len => result,
    vector::Get => result,
    vector::Set => result,
);

/// Give the qubit the element at the index, and keep the qubits of the array, because the hole gets its qubit back.
impl<I> Interpretable<I, ForwardEval> for array::Take
where
    I: SparseForwardInterp,
    I::Value: QuantumValue,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let (array, index) = (interp.read(self.vector)?, interp.read(self.index)?);
        interp.write(self.result, I::Value::element(&array, &index))?;
        interp.write(self.array_out, array)?;
        Ok(SparseForwardEffect::Next)
    }
}

/// Put the qubit back at its index of a qubit array.
impl<I> Interpretable<I, ForwardEval> for array::Set
where
    I: SparseForwardInterp,
    I::Value: QuantumValue,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let result = if self.typ.element.ty().is_linear() {
            let (array, index) = (interp.read(self.vector)?, interp.read(self.index)?);
            I::Value::updated(&array, &index, interp.read(self.value)?)
        } else {
            I::Value::untracked()
        };
        interp.write(self.result, result)?;
        Ok(SparseForwardEffect::Next)
    }
}
