//! Pair each linear operand of a register statement with the result that continues it.

use smallvec::smallvec;

use super::*;
use crate::ir::macros::no_threads;
use crate::ir::traits::{Pairs, Threads};

no_threads!(AllocRegister, FreeRegister, Pack, Split, Join);

impl Threads for LengthOf {
    fn threads(&self) -> Pairs {
        smallvec![(self.register, self.register_out)]
    }
}

impl Threads for MeasureRegister {
    fn threads(&self) -> Pairs {
        smallvec![(self.register, self.register_out)]
    }
}

impl Threads for Borrow {
    fn threads(&self) -> Pairs {
        smallvec![(self.register, self.register_out)]
    }
}

impl Threads for Release {
    fn threads(&self) -> Pairs {
        smallvec![(self.register, self.register_out)]
    }
}

impl Threads for Replace {
    fn threads(&self) -> Pairs {
        smallvec![(self.register, self.register_out)]
    }
}
