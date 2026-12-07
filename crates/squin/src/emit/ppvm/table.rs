//! Read a register cell at coordinates that the program computes at run time.
//!
//! The emitter handles such a `tensor.update` with a register table: a vihaco
//! heap array that holds the qubit index of each element. The update rule
//! rejects a body that yields another wire to its run-time cell, so each
//! qubit stays in its own element and the table of a register is a constant.
//! The emitter therefore builds each distinct table once, in the prologue of
//! `@main`, and an update in a loop reads it on every run.

use kirin::prelude::*;

use super::PpvmEmitter;
use super::PpvmError;
use super::locals::{Kind, Local};
use crate::ir::types::Shape;

impl PpvmEmitter<'_> {
    /// Give `port` the qubit index of the cell at `coordinates` of `register`, which only the run time knows.
    ///
    /// The program computes the row-major offset of the cell from the
    /// coordinates and the dimensions of `shape`, reads the qubit index from
    /// the register table, and stores it in a new `u64` slot.
    pub(super) fn cell_at_run_time(
        &mut self,
        register: SSAValue,
        coordinates: &[SSAValue],
        shape: Shape,
        port: SSAValue,
    ) -> Result<(), PpvmError> {
        let qubits = self.qubits.indices_of(register)?;
        let (table, _) = self.table(qubits);
        let slot = self.fresh_slot(Kind::U64);
        self.line(format!("cpu::cpu.load heap_ref, {table}"));
        self.line("cpu::cpu.const i64, 0".to_string());
        for (coordinate, dim) in coordinates.iter().zip(shape.dimensions()) {
            self.line(format!("cpu::cpu.const i64, {dim}"));
            self.line("cpu::cpu.mul i64".to_string());
            self.load(*coordinate)?;
            self.line("cpu::cpu.add i64".to_string());
        }
        self.line("cpu::cpu.get_item".to_string());
        self.store_into(&[slot]);
        self.set(port, vec![slot])
    }

    /// Return the slot of the table that holds `qubits`, and build the table in the prologue once.
    fn table(&mut self, qubits: Vec<u32>) -> Local {
        if let Some(slot) = self.tables.get(&qubits) {
            return *slot;
        }
        let slot = self.fresh_slot(Kind::HeapRef);
        for qubit in &qubits {
            self.prologue.push(format!("cpu::cpu.const u64, {qubit}"));
        }
        self.prologue
            .push(format!("cpu::cpu.heap_alloc {}", qubits.len()));
        self.prologue
            .push(format!("cpu::cpu.store heap_ref, {}", slot.0));
        self.tables.insert(qubits, slot);
        slot
    }
}
