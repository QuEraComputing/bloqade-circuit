//! Write the labels and branches of an `if` or a loop around its graphs.
//!
//! Each helper walks every graph once. A loop graph therefore appears once
//! in the program, and a branch back to its label runs it again.

use kirin::prelude::*;

use super::PpvmEmitter;
use super::PpvmError;
use super::locals::Local;
use crate::analysis::address::Address;
use crate::ir::query;

impl PpvmEmitter<'_> {
    /// Run the arm that `condition` selects, and store its yields in the slots of `results`.
    ///
    /// Port `k` of an arm shares the slots of `inputs[k]`, because no node of
    /// the arm can change an input. A `Qubit` result whose qubit the analysis
    /// does not know gets a `u64` slot, and each arm stores the qubit index of
    /// its yield there. If the address analysis knows the condition, the
    /// program holds only the arm that runs, because the analysis skips the other arm.
    pub(super) fn branch(
        &mut self,
        condition: SSAValue,
        arms: [DiGraph; 2],
        inputs: &[SSAValue],
        results: &[SSAValue],
    ) -> Result<(), PpvmError> {
        let targets = self.define_all_carried(results)?;
        if let Address::Bool(taken) = self.addresses.of(condition) {
            return self.arm(arms[usize::from(!taken)], inputs, &targets);
        }
        let labels = [self.label(), self.label()];
        let join = self.label();
        self.load(condition)?;
        self.line(format!("cpu::cpu.cond_br {}, {}", labels[0], labels[1]));
        // Each arm starts from the same pool, because only one arm runs.
        let start = self.qubits.checkpoint();
        let mut ends = Vec::new();
        for (arm, label) in arms.into_iter().zip(labels) {
            self.qubits.restart(&start);
            self.line(format!("cpu::cpu.label {label}"));
            self.arm(arm, inputs, &targets)?;
            self.line(format!("cpu::cpu.br {join}"));
            ends.push(self.qubits.arm_end(&start));
        }
        self.qubits.join(&start, &ends);
        self.line(format!("cpu::cpu.label {join}"));
        Ok(())
    }

    /// Run the graph of one arm on `inputs`, and copy its yields into `targets`.
    fn arm(
        &mut self,
        arm: DiGraph,
        inputs: &[SSAValue],
        targets: &[Vec<Local>],
    ) -> Result<(), PpvmError> {
        for (port, input) in query::ports(self.program, arm).into_iter().zip(inputs) {
            self.alias(port, *input)?;
        }
        self.graph(arm)?;
        let yields = query::yields(self.program, arm);
        self.copy(&yields, targets)
    }

    /// Rerun `body` until its stop flag is true, as a `while` does.
    pub(super) fn while_loop(
        &mut self,
        body: DiGraph,
        inputs: &[SSAValue],
        results: &[SSAValue],
    ) -> Result<(), PpvmError> {
        let ports = query::ports(self.program, body);
        let slots = self.carried(&ports, inputs)?;
        let (start, done) = (self.label(), self.label());
        self.line(format!("cpu::cpu.label {start}"));
        self.in_loop(|emitter| emitter.graph(body))?;
        let yields = query::yields(self.program, body);
        let (stop, values) = yields
            .split_first()
            .ok_or_else(|| PpvmError::Unsupported("a `while` graph without a stop flag".into()))?;
        // The next iteration can overwrite the slot that holds the stop flag.
        self.load(*stop)?;
        self.copy(values, &slots[..values.len()])?;
        self.line(format!("cpu::cpu.cond_br {done}, {start}"));
        self.line(format!("cpu::cpu.label {done}"));
        self.set_all(results, slots)
    }

    /// Run `body` for each index from `start` up to `end`, as a `for` does.
    pub(super) fn counted(
        &mut self,
        [start, end, step]: [SSAValue; 3],
        body: DiGraph,
        inputs: &[SSAValue],
        results: &[SSAValue],
    ) -> Result<(), PpvmError> {
        let ports = query::ports(self.program, body);
        let (index, rest) = ports
            .split_first()
            .ok_or_else(|| PpvmError::Unsupported("a `for` graph without an index".into()))?;
        let index_slots = self.carried(&[*index], &[start])?;
        let slots = self.carried(rest, inputs)?;
        let (head, run, done) = (self.label(), self.label(), self.label());
        // The index is an `i64` or a `u64`, and the bounds have the same kind.
        let kind = self.kind(*index)?;
        // A step of 0 or less runs the body zero times. A known positive step needs no check.
        if !matches!(self.addresses.of(step), Address::Int(1..)) {
            self.line(format!("cpu::cpu.const {kind}, 0"));
            self.load(step)?;
            self.line(format!("cpu::cpu.lt {kind}"));
            self.line(format!("cpu::cpu.cond_br {head}, {done}"));
        }
        self.line(format!("cpu::cpu.label {head}"));
        self.load(*index)?;
        self.load(end)?;
        self.line(format!("cpu::cpu.lt {kind}"));
        self.line(format!("cpu::cpu.cond_br {run}, {done}"));
        self.line(format!("cpu::cpu.label {run}"));
        self.in_loop(|emitter| emitter.graph(body))?;
        let yields = query::yields(self.program, body);
        self.copy(&yields, &slots[..yields.len()])?;
        self.load(*index)?;
        self.load(step)?;
        self.line(format!("cpu::cpu.add {kind}"));
        self.store_into(&index_slots[0]);
        self.line(format!("cpu::cpu.br {head}"));
        self.line(format!("cpu::cpu.label {done}"));
        self.set_all(results, slots)
    }

    /// Give each of `ports` new slots and copy the value at its position in `inputs` there.
    ///
    /// A `Qubit` port whose qubit the analysis does not know gets a `u64` slot,
    /// so the loop carries its qubit index like a classical value.
    fn carried(
        &mut self,
        ports: &[SSAValue],
        inputs: &[SSAValue],
    ) -> Result<Vec<Vec<Local>>, PpvmError> {
        let slots = self.define_all_carried(ports)?;
        self.copy(inputs, &slots)?;
        Ok(slots)
    }

    /// Define the carried slots of each of `values`.
    fn define_all_carried(&mut self, values: &[SSAValue]) -> Result<Vec<Vec<Local>>, PpvmError> {
        values
            .iter()
            .map(|value| self.define_carried(*value))
            .collect()
    }

    /// Let each of `results` use the slots at its position in `slots`.
    ///
    /// `slots` can be longer than `results`, because a loop graph has
    /// captures after its edge ports, and only the edge ports carry results.
    fn set_all(&mut self, results: &[SSAValue], slots: Vec<Vec<Local>>) -> Result<(), PpvmError> {
        for (result, slots) in results.iter().zip(slots) {
            if !slots.is_empty() {
                self.set(*result, slots)?;
            }
        }
        Ok(())
    }

    /// Run `walk` with the loop count raised by one.
    fn in_loop(
        &mut self,
        walk: impl FnOnce(&mut Self) -> Result<(), PpvmError>,
    ) -> Result<(), PpvmError> {
        self.loops += 1;
        let result = walk(self);
        self.loops -= 1;
        result
    }
}
