//! Write `tensor.update`, which runs its graph once on the selected cells of its tensors.
//!
//! The address analysis fixes the qubit of a cell at known coordinates. A
//! cell at run-time coordinates reads its qubit index from the register
//! table. Each extra port shares the slots of its input, and each extra
//! result shares the slots of its yield.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use super::unsupported;
use crate::emit::ppvm::locals::Local;
use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::tensor::{Selection, TensorUpdate};
use crate::ir::query;

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for TensorUpdate {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let offsets =
            crate::emit::tensor_offsets(self, emitter.addresses).map_err(PpvmError::Unsupported)?;
        let ports = query::ports(emitter.program, self.body);
        let count = self.cell_count();
        for (port, input) in ports.iter().skip(count).zip(&self.inputs) {
            emitter.alias(*port, *input)?;
        }
        let selections = self.selections();
        let run_time = offsets.iter().flatten().any(Option::is_none);
        if run_time {
            if count != 1 {
                return Err(unsupported(
                    "a run-time update of two or more cells, which the compiler cannot prove distinct",
                ));
            }
            let selection = selections
                .iter()
                .find(|s| s.count() == 1)
                .expect("one cell");
            if !linear(emitter, selection.tensor) {
                return Err(unsupported(
                    "a classical tensor update at run-time coordinates",
                ));
            }
            at_run_time(self, emitter, selection, ports[0])?;
        } else {
            let offsets: Vec<Vec<usize>> = offsets
                .into_iter()
                .map(|group| group.into_iter().flatten().collect())
                .collect();
            // Each classical tensor keeps its slots, and its cells share them.
            let mut stored = Vec::new();
            for (k, (selection, offsets)) in selections.iter().zip(&offsets).enumerate() {
                if !linear(emitter, selection.tensor) {
                    let ports = &ports[selection.first..selection.first + offsets.len()];
                    stored.push((k, enter(emitter, selection, ports, offsets)?));
                }
            }
            emitter.graph(self.body)?;
            let yields = query::yields(emitter.program, self.body);
            for (k, mut slots) in stored {
                let selection = &selections[k];
                for (value, offset) in yields[selection.first..].iter().zip(&offsets[k]) {
                    slots[*offset] = emitter.slots_of(*value)?[0];
                }
                emitter.set(selection.result.into(), slots)?;
            }
        }
        let yields = query::yields(emitter.program, self.body);
        for (output, value) in self.outputs.iter().zip(yields.iter().skip(count)) {
            emitter.alias((*output).into(), *value)?;
        }
        Ok(())
    }
}

/// Return whether `tensor` holds linear values, which have no CPU slots.
fn linear(emitter: &PpvmEmitter<'_>, tensor: SSAValue) -> bool {
    tensor.expect_info(emitter.program).ty().is_linear()
}

/// Give each port of a classical selection the slot of its cell, and return the slots of the tensor.
fn enter(
    emitter: &mut PpvmEmitter<'_>,
    selection: &Selection<'_>,
    ports: &[SSAValue],
    offsets: &[usize],
) -> Result<Vec<Local>, PpvmError> {
    let slots = emitter.slots_of(selection.tensor)?;
    if offsets.iter().any(|&offset| offset >= slots.len()) {
        return Err(unsupported("an index outside the stored tensor"));
    }
    for (port, &offset) in ports.iter().zip(offsets) {
        emitter.set(*port, vec![slots[offset]])?;
    }
    Ok(slots)
}

/// Run the graph of a one-cell update at run-time coordinates, with the qubit index of `port` from the register table.
///
/// The table holds the qubits of the register before the update. So the
/// body must yield the qubit of `port` back to the cell, and the rule
/// rejects a body that yields another wire there.
fn at_run_time(
    update: &TensorUpdate,
    emitter: &mut PpvmEmitter<'_>,
    selection: &Selection<'_>,
    port: SSAValue,
) -> Result<(), PpvmError> {
    emitter.cell_at_run_time(selection.tensor, selection.indices, selection.shape, port)?;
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
