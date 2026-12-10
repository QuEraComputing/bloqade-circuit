//! Add a noise channel after each gate of a stage, as a noise model says.
//!
//! The pass writes ideal kernels into noisy ones. After a gate on two
//! qubits, it adds `depolarize2` with the two-qubit probability. After any
//! other gate, it adds `depolarize` with the one-qubit probability on each
//! qubit of the gate. A probability of 0 adds no channel.

use kirin::prelude::*;
use kirin_arith::ArithType;
use kirin_constant::Constant;

use crate::ir::dialects::noise::{Depolarize, Depolarize2, NoiseOp};
use crate::ir::types::{Scalar, SquinType};
use crate::ir::{Squin, query};
use crate::rewrite::insert_near;

/// Hold the probabilities of the channels that the noise pass adds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NoiseModel {
    /// The probability of `depolarize` on each qubit of a gate that acts on one or three qubits.
    pub one_qubit: f64,
    /// The probability of `depolarize2` on the qubit pair of a gate that acts on two qubits.
    pub two_qubit: f64,
}

/// Add the channels of `model` after each gate, and return the number of channels.
pub(super) fn apply(
    rewriter: &mut Rewriter<'_, Squin>,
    model: NoiseModel,
) -> Result<usize, RewriteError> {
    let stage = rewriter.stage();
    let gates: Vec<(Statement, Vec<SSAValue>)> = query::all_graphs(stage)
        .into_iter()
        .flat_map(|graph| graph.expect_info(stage).nodes().collect::<Vec<_>>())
        .filter(|node| matches!(node.definition(stage), Squin::Gate(_)))
        .map(|node| (node, node.results(stage).map(|r| (*r).into()).collect()))
        .collect();
    let mut channels = 0;
    for (gate, qubits) in gates {
        match qubits[..] {
            [first, second] if model.two_qubit > 0.0 => {
                let p = constant(rewriter, gate, model.two_qubit)?;
                let (first_out, second_out) = (qubit(rewriter), qubit(rewriter));
                let channel = Depolarize2 {
                    p,
                    first,
                    second,
                    first_out,
                    second_out,
                };
                let node =
                    insert_near(rewriter, gate, Squin::Noise(NoiseOp::Depolarize2(channel)))?;
                rewriter.replace_all_uses_except_stmt(first, first_out, node)?;
                rewriter.replace_all_uses_except_stmt(second, second_out, node)?;
                channels += 1;
            }
            [_, _] => {}
            _ if model.one_qubit > 0.0 => {
                let p = constant(rewriter, gate, model.one_qubit)?;
                for qubit_in in qubits {
                    let qubit_out = qubit(rewriter);
                    let channel = Depolarize {
                        p,
                        qubit: qubit_in,
                        qubit_out,
                    };
                    let node =
                        insert_near(rewriter, gate, Squin::Noise(NoiseOp::Depolarize(channel)))?;
                    rewriter.replace_all_uses_except_stmt(qubit_in, qubit_out, node)?;
                    channels += 1;
                }
            }
            _ => {}
        }
    }
    Ok(channels)
}

/// Add the `f64` constant `value` next to `anchor` and return it.
fn constant(
    rewriter: &mut Rewriter<'_, Squin>,
    anchor: Statement,
    value: f64,
) -> Result<SSAValue, RewriteError> {
    let result = rewriter.new_result(SquinType::Number(ArithType::F64));
    let constant = Constant {
        value: Scalar::from(value),
        result,
        marker: std::marker::PhantomData,
    };
    insert_near(rewriter, anchor, Squin::Constant(constant))?;
    Ok(result.into())
}

/// Return a new result of type `Qubit`.
fn qubit(rewriter: &mut Rewriter<'_, Squin>) -> ResultValue {
    rewriter.new_result(SquinType::Qubit)
}
