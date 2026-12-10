//! Write each noise channel as one ppvm circuit instruction.
//!
//! ppvm reads the qubit indices first and the probabilities after them, and it
//! takes each probability as it is, with no scale. ppvm spells the Pauli
//! channel `paulierror`.

use kirin_interpreter::dialect::Interpretable;

use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::noise::*;

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Depolarize {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.channel(self, "depolarize", &[self.p])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Depolarize2 {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.channel(self, "depolarize2", &[self.p])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for PauliChannel {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.channel(self, "paulierror", &[self.px, self.py, self.pz])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for PauliChannel2 {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.channel(self, "twoqubitpaulierror", &self.probabilities)
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for QubitLeakage {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.channel(self, "leakage", &[self.p0, self.p1])
    }
}

/// Write a loss of one atom as `loss`, and a loss of two atoms as `correlatedloss`.
///
/// ppvm's `correlatedloss` takes three probabilities: both atoms lost, one
/// named atom lost, and the second atom lost after the first. A squin group
/// loses all its atoms with `p`, so the three are `p`, 0 and `p`. ppvm has
/// no loss of three or more atoms together.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for CorrelatedLoss {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        match self.qubits.len() {
            1 => emitter.channel(self, "loss", &[self.p]),
            2 => emitter.correlated_loss(self, self.p),
            count => Err(PpvmError::Unsupported(format!(
                "a correlated loss of {count} atoms"
            ))),
        }
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for QubitLoss {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.channel(self, "loss", &[self.p])
    }
}
