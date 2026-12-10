//! Give the noise statements their forward rules.
//!
//! A channel leaves each qubit in place, so each result takes the value
//! of the input qubit that it continues.

use kirin_interpreter::dialect::{
    ForwardEval, Interpretable, SparseForwardEffect, SparseForwardInterp,
};

use crate::ir::dialects::noise::for_each_channel;
use crate::ir::dialects::noise::*;
use crate::ir::traits::Threads;

/// Write the rule of each channel.
macro_rules! forwarded {
    ($($name:ident($($probability:ident),+);)+) => {
        $(impl<I: SparseForwardInterp> Interpretable<I, ForwardEval> for $name {
            fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
                for (qubit, qubit_out) in self.threads() {
                    let qubit = interp.read(qubit)?;
                    interp.write(qubit_out, qubit)?;
                }
                Ok(SparseForwardEffect::Next)
            }
        })+
    };
}

for_each_channel!(forwarded);

forwarded! {
    PauliChannel2(probabilities);
    CorrelatedLoss(p);
}
