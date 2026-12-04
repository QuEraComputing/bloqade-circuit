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
    New => array,
    Get => element,
    Set => array_out,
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

/// Keep the input tensor while the body computes the selected elements.
pub struct TensorUpdateFrame<V, E> {
    body: Option<AbstractDiGraphFrame<V, E>>,
    tensor: V,
    indices: Product<V>,
}

impl<I> Interpretable<I, ForwardEval> for TensorUpdate
where
    I: SparseForwardInterp,
    I::Value: QuantumValue + PartialEq,
    I::Frame: From<TensorUpdateFrame<I::Value, I::Error>>,
{
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let tensor = interp.read(self.tensor)?;
        let indices = if let Some(shape) = self.shape {
            self.cells()
                .map(|cell| {
                    let values = interp.read_many(cell)?;
                    Ok(I::Value::tensor_offset(shape, &values.0))
                })
                .collect::<Result<Product<_>, I::Error>>()?
        } else {
            interp.read_many(&self.indices)?
        };
        let elements = indices
            .iter()
            .map(|index| I::Value::element(&tensor, index))
            .collect();
        let body = AbstractDiGraphFrame::new(interp.stage(), interp.index(), self.body, elements);
        let frame = TensorUpdateFrame {
            body: Some(body),
            tensor,
            indices,
        };
        Ok(SparseForwardEffect::Push {
            frame: frame.into(),
            results: [self.result.into()].into_iter().collect(),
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
            if values.len() != self.indices.len() {
                return Err(InterpreterError::Custom(
                    "The tensor update needs one yield per index.",
                )
                .into());
            }
            let mut tensor = self.tensor;
            for (index, value) in self.indices.iter().zip(values.iter()) {
                tensor = V::replaced(&tensor, index, value.clone()).0;
            }
            Some([tensor].into_iter().collect())
        } else {
            None
        };
        Ok(FrameEffect::Complete(AbstractCompletion::Finished(result)))
    }
}
