//! Give the kernel its forward rule.

use kirin_interpreter::dialect::{
    ForwardEval, Interpretable, SparseForwardEffect, SparseForwardInterp,
};

use crate::ir::dialects::kernel::Kernel;

/// Go on to the next statement, because the engine enters the kernel graph through the call.
impl<I: SparseForwardInterp> Interpretable<I, ForwardEval> for Kernel {
    fn interpret(&self, _interp: &mut I) -> Result<I::Effect, I::Error> {
        Ok(SparseForwardEffect::Next)
    }
}
