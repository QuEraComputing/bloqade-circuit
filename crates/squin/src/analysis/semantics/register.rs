//! Give the register statements their forward rules.

use kirin_interpreter::dialect::{
    ForwardEval, Interpretable, SparseForwardEffect, SparseForwardInterp,
};

use crate::analysis::QuantumValue;
use crate::ir::dialects::register::{AllocRegister, FreeRegister, LengthOf, MeasureRegister, Pack};

impl<I> Interpretable<I, ForwardEval> for AllocRegister
where
    I: SparseForwardInterp,
    I::Value: QuantumValue,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let register = I::Value::allocated_register(interp.statement(), self.size);
        interp.write(self.register, register)?;
        Ok(SparseForwardEffect::Next)
    }
}

impl<I: SparseForwardInterp> Interpretable<I, ForwardEval> for FreeRegister {
    fn interpret(&self, _interp: &mut I) -> Result<I::Effect, I::Error> {
        Ok(SparseForwardEffect::Next)
    }
}

impl<I> Interpretable<I, ForwardEval> for Pack
where
    I: SparseForwardInterp,
    I::Value: QuantumValue,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let qubits = self.qubits.iter().map(|qubit| interp.read(*qubit));
        let register = I::Value::packed(qubits.collect::<Result<_, _>>()?);
        interp.write(self.register, register)?;
        Ok(SparseForwardEffect::Next)
    }
}

impl<I> Interpretable<I, ForwardEval> for LengthOf
where
    I: SparseForwardInterp,
    I::Value: QuantumValue,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let register = interp.read(self.register)?;
        interp.write(self.length, I::Value::length(&register))?;
        interp.write(self.register_out, register)?;
        Ok(SparseForwardEffect::Next)
    }
}

impl<I> Interpretable<I, ForwardEval> for MeasureRegister
where
    I: SparseForwardInterp,
    I::Value: QuantumValue,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        interp.write(self.results, I::Value::untracked())?;
        Ok(SparseForwardEffect::Next)
    }
}
