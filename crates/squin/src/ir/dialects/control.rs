//! Define the control flow statements, each of which owns dataflow graphs.
//!
//! A statement hands its `inputs` to the ports of a graph in order. Kirin
//! lists the edge ports of a graph first and its capture ports after them,
//! so the first inputs fill the edge ports and the rest fill the captures.
//! An edge port carries a linear value or a value that a loop changes. A
//! capture carries a classical value that stays the same in every run.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;
use kirin_interpreter::Interpretable;

use crate::ir::macros::{delegate, plain};
use crate::ir::traits::Threads;
use crate::ir::types::SquinType;

/// Run `then_body` if `condition` holds and `else_body` if it does not.
///
/// Both graphs have the same ports, and each one yields one value for each
/// result. The yields of the graph that runs become `results`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(
    format = "$if {condition} ({inputs}) then {then_body} else {else_body}[ -> {results:type}]"
)]
pub struct If {
    pub condition: SSAValue,
    pub inputs: Vec<SSAValue>,
    pub then_body: DiGraph,
    pub else_body: DiGraph,
    pub results: Vec<ResultValue>,
}

/// Run `body` once for each index from `start` up to `end`, in steps of `step`.
///
/// Port 0 of the graph receives the index. The next ports receive `inputs`.
/// The graph yields one value for each edge port after the index, and the
/// next run receives those values. After the last run they become `results`.
/// The verifier rejects a constant step of 0 or less, and ppvm runs the body
/// zero times for such a step that it learns only at run time.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$for {start}..{end} step {step} ({inputs}) do {body}[ -> {results:type}]")]
pub struct For {
    pub start: SSAValue,
    pub end: SSAValue,
    pub step: SSAValue,
    pub inputs: Vec<SSAValue>,
    pub body: DiGraph,
    pub results: Vec<ResultValue>,
}

/// Run `body` until it yields a true stop flag, as a repeat-until-success loop does.
///
/// The first run receives `inputs` at the ports of the graph. The graph
/// yields the stop flag, a `Bool`, and then one value for each edge port. If
/// the flag is false, the next run receives those values. If it is true,
/// they become `results`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$while ({inputs}) do {body}[ -> {results:type}]")]
pub struct While {
    pub inputs: Vec<SSAValue>,
    pub body: DiGraph,
    pub results: Vec<ResultValue>,
}

/// Hold one statement of the control flow dialect.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[wraps]
#[kirin(builders, type = SquinType)]
pub enum Control {
    If(If),
    For(For),
    While(While),
}

delegate!(Control { If, For, While });

// A run can allocate, free and measure qubits, so a result does not always
// continue the input at its position.
plain!(Threads, for If, For, While);
