//! Define the kernel: a function whose body is one dataflow graph.

// The builders that `derive(Dialect)` generates write `field: field`, and clippy
// reports that code at the fields of this file.
#![allow(clippy::redundant_field_names)]

use kirin::prelude::*;

use crate::ir::traits::Threads;
use crate::ir::types::SquinType;

/// Define a function whose body is the graph `body`.
///
/// The ports of the graph receive the arguments of a call, in order, so the
/// graph has no captures. The graph yields one value for each element of the
/// return type, so a tuple such as `(Wire, MeasurementResult)` gives two yields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "fn {:name}{sig} {body}")]
pub struct Kernel {
    #[kirin(callable_body)]
    pub body: DiGraph,
    pub sig: Signature<SquinType>,
}

impl Threads for Kernel {}
