//! Give each squin statement its `ForwardEval` rule.
//!
//! Each file holds the rules of one dialect. The wrapper enums, such as
//! `Squin` and `Gate`, derive Kirin's `Interpretable`, which forwards every
//! semantic key to the statement of each variant.

/// Give the result of each listed statement a value that the domain does not track.
///
/// A measurement outcome is known only when the program runs, and the
/// address domain tracks no classical tensor.
macro_rules! untracked {
    ($($statement:ty => $result:ident),+ $(,)?) => {$(
        impl<I> kirin_interpreter::dialect::Interpretable<I, kirin_interpreter::dialect::ForwardEval> for $statement
        where
            I: kirin_interpreter::dialect::SparseForwardInterp,
            I::Value: crate::analysis::QuantumValue,
        {
            fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
                let untracked = <I::Value as crate::analysis::QuantumValue>::untracked();
                interp.write(self.$result, untracked)?;
                Ok(kirin_interpreter::dialect::SparseForwardEffect::Next)
            }
        }
    )+};
}

mod branch;
mod counted;
mod gate;
mod kernel;
mod measurement;
mod noise;
mod qubit;
mod register;
mod tensor;
mod while_loop;

pub use branch::BranchFrame;
pub use counted::CountedFrame;
pub use tensor::TensorUpdateFrame;
pub use while_loop::WhileFrame;
