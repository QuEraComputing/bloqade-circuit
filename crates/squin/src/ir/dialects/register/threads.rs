//! Pair each linear operand of a register statement with the result that continues it.

use smallvec::smallvec;

use super::*;
use crate::ir::macros::no_threads;
use crate::ir::traits::{Pairs, Threads};

no_threads!(AllocRegister, FreeRegister, Pack, Split, Join, MeasureRegister);

impl Threads for LengthOf {
    fn threads(&self) -> Pairs {
        smallvec![(self.register, self.register_out)]
    }
}
