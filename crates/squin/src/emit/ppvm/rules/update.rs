//! Write `tensor.update`, which runs its graph once on the selected cells.
//!
//! The address analysis fixes the qubit of a cell at known coordinates. A
//! cell at run-time coordinates reads its qubit index from the register
//! table. Each extra port shares the slots of its input, and each extra
//! result shares the slots of its yield.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use super::unsupported;
use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::tensor::TensorUpdate;
use crate::ir::query;

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for TensorUpdate {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let offsets =
            crate::emit::tensor_offsets(self, emitter.addresses).map_err(PpvmError::Unsupported)?;
        let ports = query::ports(emitter.program, self.body);
        let count = offsets.len();
        for (port, input) in ports.iter().skip(count).zip(&self.inputs) {
            emitter.alias(*port, *input)?;
        }
        let linear = self.tensor.expect_info(emitter.program).ty().is_linear();
        let known: Option<Vec<usize>> = offsets.into_iter().collect();
        match (known, linear) {
            (Some(_), true) => emitter.graph(self.body)?,
            (Some(offsets), false) => classical(self, emitter, &ports, offsets)?,
            (None, true) if count == 1 => run_time(self, emitter, ports[0])?,
            (None, true) => {
                return Err(unsupported(
                    "a run-time update of two or more cells, which the compiler cannot prove distinct",
                ));
            }
            (None, false) => {
                return Err(unsupported(
                    "a classical tensor update at run-time coordinates",
                ));
            }
        }
        let yields = query::yields(emitter.program, self.body);
        for (output, value) in self.outputs.iter().zip(yields.iter().skip(count)) {
            emitter.alias((*output).into(), *value)?;
        }
        Ok(())
    }
}

/// Run the graph of an update of a classical tensor, whose cells share the slots of the tensor.
fn classical(
    update: &TensorUpdate,
    emitter: &mut PpvmEmitter<'_>,
    ports: &[SSAValue],
    offsets: Vec<usize>,
) -> Result<(), PpvmError> {
    let mut slots = emitter.slots_of(update.tensor)?;
    if offsets.iter().any(|&offset| offset >= slots.len()) {
        return Err(unsupported("an index outside the stored tensor"));
    }
    for (port, &offset) in ports.iter().zip(&offsets) {
        emitter.set(*port, vec![slots[offset]])?;
    }
    emitter.graph(update.body)?;
    for (value, offset) in query::yields(emitter.program, update.body)
        .into_iter()
        .zip(offsets)
    {
        slots[offset] = emitter.slots_of(value)?[0];
    }
    emitter.set(update.result.into(), slots)
}

/// Run the graph of a one-cell update at run-time coordinates, with the qubit index of `port` from the register table.
///
/// The table holds the qubits of the register before the update. So the
/// body must yield the qubit of `port` back to the cell, and the rule
/// rejects a body that yields another wire there.
fn run_time(
    update: &TensorUpdate,
    emitter: &mut PpvmEmitter<'_>,
    port: SSAValue,
) -> Result<(), PpvmError> {
    emitter.cell_at_run_time(update.tensor, &update.indices, update.shape, port)?;
    emitter.graph(update.body)?;
    let yielded = query::yields(emitter.program, update.body).first().copied();
    let returned =
        yielded.and_then(|value| crate::emit::ppvm::trace::port_of(emitter.program, value));
    if returned != Some(port) {
        return Err(unsupported(
            "a run-time tensor update whose body yields another wire to its cell",
        ));
    }
    Ok(())
}
