//! Give the counted `for` its forward rule and the frame that runs its graph.
//!
//! The frame follows Kirin's `AbstractScfForFrame`. After each run, the frame
//! joins the entry facts of the next run into the entry facts of the runs
//! before. The index is a constant on the first run and `Top` from the second
//! run on, so an update at the loop index has no fixed qubit. The frame stops
//! when the entry facts stop changing.

use std::marker::PhantomData;

use kirin::prelude::{CompileStage, DiGraph, Lattice, Product, SSAValue};
use kirin_interpreter::dialect::{
    ForwardEval, Interpretable, SparseForwardEffect, SparseForwardInterp,
};
use kirin_interpreter::{
    AbstractCompletion, AbstractDiGraphFrame, EnvIndex, ForwardDataflowFrameEngine, Frame,
    FrameEffect, InterpreterError,
};
use kirin_scf::ForLoopValue;

use crate::ir::dialects::control::For;

/// Push a frame that runs the graph until its entry facts stop changing.
impl<I> Interpretable<I, ForwardEval> for For
where
    I: SparseForwardInterp,
    I::Value: ForLoopValue + PartialEq,
    I::Error: From<InterpreterError>,
    I::Frame: From<CountedFrame<I::Value, I::Error>>,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let index = interp.read(self.start)?;
        let inputs = interp.read_many(&self.inputs)?;
        let frame = CountedFrame {
            stage: interp.stage(),
            env: interp.index(),
            body: self.body,
            end: self.end,
            step: self.step,
            entry: std::iter::once(index)
                .chain(inputs.iter().cloned())
                .collect(),
            inits: inputs.iter().take(self.results.len()).cloned().collect(),
            carried: self.results.len(),
            finish: None,
            runs: 0,
            entered: false,
            _error: PhantomData,
        };
        let results: Product<SSAValue> = self.results.iter().copied().map(Into::into).collect();
        Ok(SparseForwardEffect::Push {
            frame: frame.into(),
            results,
        })
    }
}

/// Run the graph of a `for` and join the yields of the runs that can be the last one.
pub struct CountedFrame<V, E> {
    stage: CompileStage,
    env: EnvIndex,
    body: DiGraph,
    end: SSAValue,
    step: SSAValue,
    /// Hold the facts at the ports of the next run: the index, the edge ports, then the captures.
    entry: Product<V>,
    /// Hold the facts of the edge ports before the first run, which are the results of a loop that never runs.
    inits: Product<V>,
    /// Count the edge ports after the index.
    carried: usize,
    finish: Option<Product<V>>,
    runs: usize,
    entered: bool,
    _error: PhantomData<fn() -> E>,
}

impl<V: Clone, E: From<InterpreterError>> CountedFrame<V, E> {
    /// Return the fact of the index port for the next run.
    fn index(&self) -> Result<V, E> {
        let missing = "a `for` graph without its index port";
        self.entry
            .iter()
            .next()
            .cloned()
            .ok_or_else(|| E::from(InterpreterError::Custom(missing)))
    }

    /// Return the facts of the next run: `index`, the yields, and the captures again.
    fn next_entry(&self, index: V, yielded: &Product<V>) -> Product<V> {
        let captures = self.entry.iter().skip(1 + self.carried).cloned();
        std::iter::once(index)
            .chain(yielded.iter().cloned())
            .chain(captures)
            .collect()
    }
}

impl<I, F, V, E> Frame<I, F> for CountedFrame<V, E>
where
    I: ForwardDataflowFrameEngine<Value = V, Error = E>,
    F: From<AbstractDiGraphFrame<V, E>>,
    V: Clone + PartialEq + ForLoopValue + Lattice,
    E: From<InterpreterError>,
{
    type Completion = AbstractCompletion<V>;

    fn step_into(mut self, interp: &mut I) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        if !self.entered {
            self.entered = true;
            let end = interp.env_read(self.env, self.end)?;
            match self.index()?.loop_condition(&end) {
                Some(false) => {
                    let results = Some(self.inits);
                    return Ok(FrameEffect::Complete(AbstractCompletion::Finished(results)));
                }
                // The loop may run zero times, so the inputs can be the results.
                None => self.finish = Some(self.inits.clone()),
                Some(true) => {}
            }
            self.runs = 1;
        }
        let body = AbstractDiGraphFrame::new(self.stage, self.env, self.body, self.entry.clone());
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
            "a `for` graph finished without a yield",
        )))
    }

    fn resume_into(
        mut self,
        completion: Self::Completion,
        interp: &mut I,
    ) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        let AbstractCompletion::Finished(Some(yielded)) = completion else {
            return Err(E::from(InterpreterError::Custom(
                "a `for` graph finished in a way that a yield cannot",
            )));
        };
        let step = interp.env_read(self.env, self.step)?;
        let next = self
            .index()?
            .loop_step(&step)
            .ok_or_else(|| E::from(InterpreterError::LoopStepOverflow))?;
        let end = interp.env_read(self.env, self.end)?;
        // A run can be the last one unless the analysis knows that another run follows.
        let (last, again) = match next.loop_condition(&end) {
            Some(false) => (true, false),
            Some(true) => (false, true),
            None => (true, true),
        };
        if last {
            self.finish = Some(match self.finish.take() {
                None => yielded.clone(),
                Some(finish) => interp.analysis_merge(&finish, &yielded, 0)?,
            });
        }
        if !again {
            return Ok(FrameEffect::Complete(AbstractCompletion::Finished(
                self.finish,
            )));
        }
        let next_entry = self.next_entry(next, &yielded);
        let joined = interp.analysis_merge(&self.entry, &next_entry, self.runs)?;
        if joined == self.entry {
            return Ok(FrameEffect::Complete(AbstractCompletion::Finished(
                self.finish,
            )));
        }
        self.entry = joined;
        self.runs += 1;
        if self.runs > interp.max_iterations() {
            return Err(E::from(InterpreterError::FixpointDiverged));
        }
        Ok(FrameEffect::Continue(self))
    }
}
