//! Give each statement in squin its `EmitDot` rule.
//!
//! Each file holds the rules of one group of dialects. A rule picks how the
//! simple view shows the statement: as a node, folded into the labels that
//! read it, or hidden. The full view draws every statement as a node.

/// Implement the rule of each statement in the list as one call of the emitter.
macro_rules! rules {
    ($($statement:ty => |$this:ident, $emitter:ident| $body:expr;)*) => {$(
        impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for $statement {
            fn interpret(&self, $emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
                let $this = self;
                $body;
                Ok(())
            }
        }
    )*};
}

mod classical;
mod control;
mod loops;
mod quantum;
mod register;
mod tensor;
