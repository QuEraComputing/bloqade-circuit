//! State the types of the kernel.

use super::Typed;
use crate::ir::dialects::kernel::Kernel;
use crate::verify::TypeCheck;

/// Check that the ports take the parameter types and the yield gives the return type.
impl Typed for Kernel {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.kernel(self.body, &self.sig);
    }
}
