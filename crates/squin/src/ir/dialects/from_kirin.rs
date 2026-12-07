//! Implement the squin statement traits for the Kirin statements that `Squin` includes.

use kirin_arith::Arith;
use kirin_bitwise::Bitwise;
use kirin_cmp::Cmp;
use kirin_constant::Constant;
use kirin_function::Call;

use crate::ir::macros::no_threads;
use crate::ir::types::{Scalar, SquinType};

no_threads!(Constant<Scalar, SquinType>, Arith<SquinType>, Cmp<SquinType>, Bitwise<SquinType>);

// A call can allocate, free and measure qubits, so a result does not always continue the argument at its position.
no_threads!(Call<SquinType>);
