//! Give the `if` its forward rule and the frame that runs its arms.

use std::collections::VecDeque;
use std::marker::PhantomData;

use kirin::prelude::{CompileStage, DiGraph, Lattice, Product, SSAValue};
use kirin_interpreter::dialect::{
    ForwardEval, Interpretable, SparseForwardEffect, SparseForwardInterp,
};
use kirin_interpreter::{
    AbstractCompletion, AbstractDiGraphFrame, BranchCondition, EnvIndex,
    ForwardDataflowFrameEngine, Frame, FrameEffect, InterpreterError,
};

use crate::ir::dialects::control::If;

/// Push a frame that runs the arm that the condition selects, or both arms.
impl<I> Interpretable<I, ForwardEval> for If
where
    I: SparseForwardInterp,
    I::Value: BranchCondition + PartialEq,
    I::Error: From<InterpreterError>,
    I::Frame: From<BranchFrame<I::Value, I::Error>>,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let arms = match interp.read(self.condition)?.is_truthy() {
            Some(true) => vec![self.then_body],
            Some(false) => vec![self.else_body],
            None => vec![self.then_body, self.else_body],
        };
        let inputs = interp.read_many(&self.inputs)?;
        let frame = BranchFrame::new(interp.stage(), interp.index(), arms, inputs);
        let results: Product<SSAValue> = self.results.iter().copied().map(Into::into).collect();
        Ok(SparseForwardEffect::Push {
            frame: frame.into(),
            results,
        })
    }
}

/// Run each remaining arm graph with the inputs at its ports, and join the yields.
pub struct BranchFrame<V, E> {
    stage: CompileStage,
    index: EnvIndex,
    arms: VecDeque<DiGraph>,
    inputs: Product<V>,
    joined: Option<Product<V>>,
    _error: PhantomData<fn() -> E>,
}

impl<V, E> BranchFrame<V, E> {
    /// Start a frame that runs each arm in `arms` on the facts `inputs`.
    fn new(stage: CompileStage, index: EnvIndex, arms: Vec<DiGraph>, inputs: Product<V>) -> Self {
        Self {
            stage,
            index,
            arms: arms.into(),
            inputs,
            joined: None,
            _error: PhantomData,
        }
    }
}

impl<I, F, V, E> Frame<I, F> for BranchFrame<V, E>
where
    I: ForwardDataflowFrameEngine<Value = V, Error = E>,
    F: From<AbstractDiGraphFrame<V, E>>,
    V: Clone + PartialEq + Lattice,
    E: From<InterpreterError>,
{
    type Completion = AbstractCompletion<V>;

    fn step_into(mut self, _interp: &mut I) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        let Some(arm) = self.arms.pop_front() else {
            return Ok(FrameEffect::Complete(AbstractCompletion::Finished(
                self.joined,
            )));
        };
        let body = AbstractDiGraphFrame::new(self.stage, self.index, arm, self.inputs.clone());
        Ok(FrameEffect::Push {
            parent: self,
            child: body.into(),
        })
    }

    fn resume_done_into(
        self,
        _interp: &mut I,
    ) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        Err(E::from(InterpreterError::Custom(
            "an `if` arm finished without a yield",
        )))
    }

    fn resume_into(
        mut self,
        completion: Self::Completion,
        interp: &mut I,
    ) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        match completion {
            AbstractCompletion::Finished(Some(values)) => {
                self.joined = Some(match self.joined.take() {
                    None => values,
                    Some(joined) => interp.analysis_merge(&joined, &values, 0)?,
                });
                Ok(FrameEffect::Continue(self))
            }
            AbstractCompletion::Finished(None) => Ok(FrameEffect::Continue(self)),
            _ => Err(E::from(InterpreterError::Custom(
                "an `if` arm finished in a way that a yield cannot",
            ))),
        }
    }
}
