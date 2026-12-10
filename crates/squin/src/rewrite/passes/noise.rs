//! Add a noise channel after each gate of a stage, as a noise model says.
//!
//! The pass writes ideal kernels into noisy ones. After a gate on two
//! qubits, it adds `depolarize2` with the two-qubit probability. After any
//! other gate, it adds `depolarize` with the one-qubit probability on each
//! qubit of the gate, including each qubit of a gate on three qubits such as
//! `ccz`. A probability of 0 adds no channel. Each graph gets at most one
//! constant for each of the two probabilities, and every channel in that
//! graph reads it.

use std::collections::HashMap;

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
    let gates: Vec<(DiGraph, Statement, Vec<SSAValue>)> = query::all_graphs(stage)
        .into_iter()
        .flat_map(|graph| {
            let nodes = graph.expect_info(stage).nodes();
            nodes.map(move |node| (graph, node)).collect::<Vec<_>>()
        })
        .filter(|(_, node)| matches!(node.definition(stage), Squin::Gate(_)))
        .map(|(graph, node)| {
            let qubits = node.results(stage).map(|r| (*r).into()).collect();
            (graph, node, qubits)
        })
        .collect();
    // The key is the graph and whether the constant holds the two-qubit probability.
    let mut constants: HashMap<(DiGraph, bool), SSAValue> = HashMap::new();
    let mut probability = |rewriter: &mut Rewriter<'_, Squin>, graph, gate, two| {
        if let Some(p) = constants.get(&(graph, two)) {
            return Ok(*p);
        }
        let value = if two {
            model.two_qubit
        } else {
            model.one_qubit
        };
        let p = constant(rewriter, gate, value)?;
        constants.insert((graph, two), p);
        Ok::<_, RewriteError>(p)
    };
    let mut channels = 0;
    for (graph, gate, qubits) in gates {
        match qubits[..] {
            [first, second] if model.two_qubit > 0.0 => {
                let p = probability(rewriter, graph, gate, true)?;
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
                let p = probability(rewriter, graph, gate, false)?;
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
