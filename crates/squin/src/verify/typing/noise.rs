//! Check the types of the noise statements.

use kirin::prelude::*;
use kirin_arith::ArithType;

use super::{TypeCheck, Typed};
use crate::ir::dialects::noise::for_each_channel;
use crate::ir::dialects::noise::*;
use crate::ir::traits::Threads;
use crate::ir::types::SquinType;

/// Require each probability of a channel to be an `f64` and each qubit to be a `Qubit`.
macro_rules! typed {
    ($($name:ident($($probability:ident),+);)+) => {
        $(impl Typed for $name {
            fn check<C: TypeCheck>(&self, typing: &mut C) {
                let probabilities: &[SSAValue] = &[$(self.$probability),+];
                typing.each(probabilities.iter().copied(), SquinType::Number(ArithType::F64));
                for (qubit, qubit_out) in self.threads() {
                    typing.expect(qubit, SquinType::Qubit);
                    typing.expect(qubit_out, SquinType::Qubit);
                }
            }
        })+
    };
}

for_each_channel!(typed);

delegate!(NoiseOp {
    Depolarize,
    Depolarize2,
    PauliChannel,
    PauliChannel2,
    QubitLoss,
    QubitLeakage,
    CorrelatedLoss,
});

/// Require 15 `f64` probabilities and two qubits.
impl Typed for PauliChannel2 {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.arity(15, self.probabilities.len());
        let float = SquinType::Number(ArithType::F64);
        typing.each(self.probabilities.iter().copied(), float);
        qubits(self, typing);
    }
}

/// Require an `f64` probability and one output qubit for each input qubit.
impl Typed for CorrelatedLoss {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.p, SquinType::Number(ArithType::F64));
        typing.arity(self.qubits.len(), self.qubits_out.len());
        qubits(self, typing);
    }
}

/// Require each linear operand of `channel` and its result to be a `Qubit`.
fn qubits<C: TypeCheck>(channel: &impl Threads, typing: &mut C) {
    for (qubit, qubit_out) in channel.threads() {
        typing.expect(qubit, SquinType::Qubit);
        typing.expect(qubit_out, SquinType::Qubit);
    }
}
