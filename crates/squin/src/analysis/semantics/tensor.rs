//! Give the tensor statements their forward rules.

use kirin::prelude::{Lattice, Product};
use kirin_interpreter::dialect::{
    ForwardEval, Interpretable, SparseForwardEffect, SparseForwardInterp,
};
use kirin_interpreter::{
    AbstractCompletion, AbstractDiGraphFrame, ForwardDataflowFrameEngine, Frame, FrameEffect,
    InterpreterError,
};

use crate::analysis::QuantumValue;
use crate::ir::dialects::tensor::{Get, Len, New, Offset, Set, TensorUpdate};

untracked!(
    New => tensor,
    Get => element,
    Set => tensor_out,
    Len => length,
);

impl<I: SparseForwardInterp> Interpretable<I, ForwardEval> for Offset
where
    I::Value: QuantumValue,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let coordinates: Vec<_> = self
            .indices
            .iter()
            .map(|&id| interp.read(id))
            .collect::<Result<_, _>>()?;
        interp.write(
            self.result,
            I::Value::tensor_offset(self.shape, &coordinates),
        )?;
        Ok(SparseForwardEffect::Next)
    }
}

/// Keep the input tensors while the body computes the selected elements and the extra values.
///
/// `indices` holds the flat index of each selected cell of each tensor.
pub struct TensorUpdateFrame<V, E> {
    body: Option<AbstractDiGraphFrame<V, E>>,
    tensors: Vec<V>,
    indices: Vec<Vec<V>>,
}

impl<I> Interpretable<I, ForwardEval> for TensorUpdate
where
    I: SparseForwardInterp,
    I::Value: QuantumValue + PartialEq,
    I::Frame: From<TensorUpdateFrame<I::Value, I::Error>>,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let (mut tensors, mut indices, mut elements) = (Vec::new(), Vec::new(), Vec::new());
        for selection in self.selections() {
            let tensor = interp.read(selection.tensor)?;
            let mut offsets = Vec::new();
            for cell in selection.cells() {
                let values = interp.read_many(cell)?;
                let offset = I::Value::tensor_offset(selection.shape, &values.0);
                elements.push(I::Value::element(&tensor, &offset));
                offsets.push(offset);
            }
            tensors.push(tensor);
            indices.push(offsets);
        }
        elements.extend(interp.read_many(&self.inputs)?.0);
        let elements: Product<_> = elements.into_iter().collect();
        let body = AbstractDiGraphFrame::new(interp.stage(), interp.index(), self.body, elements);
        let frame = TensorUpdateFrame {
            body: Some(body),
            tensors,
            indices,
        };
        Ok(SparseForwardEffect::Push {
            frame: frame.into(),
            results: self
                .results
                .iter()
                .chain(&self.outputs)
                .copied()
                .map(Into::into)
                .collect(),
        })
    }
}

impl<I, F, V, E> Frame<I, F> for TensorUpdateFrame<V, E>
where
    I: ForwardDataflowFrameEngine<Value = V, Error = E>,
    F: From<AbstractDiGraphFrame<V, E>>,
    V: Clone + PartialEq + Lattice + QuantumValue,
    E: From<InterpreterError>,
{
    type Completion = AbstractCompletion<V>;

    fn step_into(mut self, _interp: &mut I) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        let body = self.body.take().expect("The update enters its body once.");
        Ok(FrameEffect::Push {
            parent: self,
            child: body.into(),
        })
    }

    fn resume_done_into(
        self,
        _interp: &mut I,
    ) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        Err(InterpreterError::Custom("The tensor update body must yield its elements.").into())
    }

    fn resume_into(
        self,
        completion: Self::Completion,
        _interp: &mut I,
    ) -> Result<FrameEffect<Self, Self::Completion, F>, E> {
        let AbstractCompletion::Finished(yields) = completion else {
            return Err(InterpreterError::Custom(
                "The tensor update body must yield its elements.",
            )
            .into());
        };
        let result = if let Some(values) = yields {
            let count = self.indices.iter().map(Vec::len).sum();
            if values.len() < count {
                return Err(InterpreterError::Custom(
                    "The tensor update needs one yield per index.",
                )
                .into());
            }
            let (cells, extra) = values.0.split_at(count);
            let mut cells = cells.iter();
            let mut results = Vec::new();
            for (mut tensor, indices) in self.tensors.into_iter().zip(&self.indices) {
                for (index, value) in indices.iter().zip(cells.by_ref()) {
                    tensor = V::updated(&tensor, index, value.clone());
                }
                results.push(tensor);
            }
            Some(results.into_iter().chain(extra.iter().cloned()).collect())
        } else {
            None
        };
        Ok(FrameEffect::Complete(AbstractCompletion::Finished(result)))
    }
}
