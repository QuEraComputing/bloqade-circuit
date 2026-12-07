//! Write the kernel and the control flow statements.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::control::{For, If, While};
use crate::ir::dialects::kernel::Kernel;

/// Write nothing, because the emitter starts at the kernel graph.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Kernel {
    fn interpret(&self, _emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        Ok(())
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for If {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let arms = [self.then_body, self.else_body];
        emitter.branch(self.condition, arms, &self.inputs, &values(&self.results))
    }
}

/// Write the graph once, with a test of the index at its head and a branch back at its end.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for For {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let bounds = [self.start, self.end, self.step];
        emitter.counted(bounds, self.body, &self.inputs, &values(&self.results))
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for While {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.while_loop(self.body, &self.inputs, &values(&self.results))
    }
}

/// Return `results` as SSA values.
fn values(results: &[ResultValue]) -> Vec<SSAValue> {
    results.iter().map(|result| (*result).into()).collect()
}

crate::emit::inline_first!(PpvmEmitter, EmitPpvm, PpvmError);
