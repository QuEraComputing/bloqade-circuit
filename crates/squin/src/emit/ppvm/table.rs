//! Read the qubit of a register element at an index that the program computes at run time.
//!
//! The emitter handles such an `array.take` with a register table: a vihaco
//! heap array that holds the qubit index of each element. The `array.set`
//! rule rejects a set at a run-time index that puts back another qubit, so
//! each qubit stays in its own element and the table of a register is a
//! constant. The emitter therefore builds each distinct table once, in the
//! prologue of `@main`, and a take in a loop reads it on every run.

use kirin::prelude::*;

use super::PpvmEmitter;
use super::PpvmError;
use super::locals::{Kind, Local};

impl PpvmEmitter<'_> {
    /// Give `qubit` the qubit index of the element at `index` of `register`, which only the run time knows.
    ///
    /// The program reads the qubit index from the register table and stores it
    /// in a new `u64` slot.
    pub(super) fn qubit_at_run_time(
        &mut self,
        register: SSAValue,
        index: SSAValue,
        qubit: SSAValue,
    ) -> Result<(), PpvmError> {
        let qubits = self.qubits.indices_of(register)?;
        let (table, _) = self.table(qubits);
        let slot = self.fresh_slot(Kind::U64);
        self.line(format!("cpu::cpu.load heap_ref, {table}"));
        self.load(index)?;
        self.line("cpu::cpu.get_item".to_string());
        self.store_into(&[slot]);
        self.set(qubit, vec![slot])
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
