//! Implement the squin statement traits for the Kirin statements that `Squin` includes.

use kirin_arith::Arith;
use kirin_bitwise::Bitwise;
use kirin_cmp::Cmp;
use kirin_constant::Constant;
use kirin_function::Call;

use crate::ir::macros::plain;
use crate::ir::traits::Threads;
use crate::ir::types::{Scalar, SquinType};

plain!(Threads, for Constant<Scalar, SquinType>, Arith<SquinType>, Cmp<SquinType>, Bitwise<SquinType>);

// A call can allocate, free and measure qubits, so a result does not always continue the argument at its position.
plain!(Threads, for Call<SquinType>);
