//! Give each qubit a fixed index, as ppvm numbers its qubits.

use std::collections::HashMap;

use kirin::prelude::*;

use crate::analysis::address::{Address, Addresses, QubitId};
use crate::ir::{Squin, query};

/// Name a `Qubit` value or a register whose qubits the address analysis does not know.
#[derive(Debug)]
pub(super) struct UnknownQubit(pub(super) String);

/// Hold the index of each live qubit and the indices that freed qubits left.
///
/// An allocation takes a freed index before it takes a new one, so the indices
/// stay dense. The caller resets a reused index, because its qubit can hold
/// any state.
pub(super) struct Qubits<'a> {
    program: &'a StageInfo<Squin>,
    addresses: &'a Addresses<'a>,
    indices: HashMap<QubitId, u32>,
    freed: Vec<u32>,
    next: u32,
    /// Log each index that an allocation gave, so the arms of an `if` can tell what they took.
    taken: Vec<u32>,
}

/// Hold the free list and the allocation log of a pool at the start of the arms of an `if`.
pub(super) struct Checkpoint {
    freed: Vec<u32>,
    next: u32,
    taken: usize,
}

/// Hold the free list at the end of one arm and the indices that the arm took.
pub(super) struct ArmEnd {
    freed: Vec<u32>,
    taken: Vec<u32>,
}

impl<'a> Qubits<'a> {
    /// Start a qubit index pool for the stage `program` with the qubit facts `addresses`.
    pub(super) fn new(program: &'a StageInfo<Squin>, addresses: &'a Addresses<'a>) -> Self {
        Self {
            program,
            addresses,
            indices: HashMap::new(),
            freed: Vec::new(),
            next: 0,
            taken: Vec::new(),
        }
    }

    /// Return the number of indices that the program uses.
    pub(super) fn count(&self) -> u32 {
        self.next
    }

    /// Give an index to each qubit of the new `Qubit` value or register `value`.
    ///
    /// The result holds each index with a flag that is true if a freed qubit
    /// had the index before.
    pub(super) fn allocate(&mut self, value: SSAValue) -> Result<Vec<(u32, bool)>, UnknownQubit> {
        let mut given = Vec::new();
        for qubit in self.qubits(value)? {
            let (index, reused) = match self.freed.pop() {
                Some(index) => (index, true),
                None => {
                    self.next += 1;
                    (self.next - 1, false)
                }
            };
            self.indices.insert(qubit, index);
            self.taken.push(index);
            given.push((index, reused));
        }
        Ok(given)
    }

    /// Record the pool before the arms of an `if`.
    pub(super) fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            freed: self.freed.clone(),
            next: self.next,
            taken: self.taken.len(),
        }
    }

    /// Give the next arm the free list of `start`, so it takes no index that an earlier arm took.
    pub(super) fn restart(&mut self, start: &Checkpoint) {
        self.freed = start.freed.clone();
        self.taken.truncate(start.taken);
    }

    /// Return the free list and the taken indices of the arm that just ended.
    pub(super) fn arm_end(&self, start: &Checkpoint) -> ArmEnd {
        ArmEnd {
            freed: self.freed.clone(),
            taken: self.taken[start.taken..].to_vec(),
        }
    }

    /// Keep free after the `if` only the indices that are free at the end of every arm.
    ///
    /// An index is free at the end of an arm if the arm freed it, or if the arm
    /// never took it and no qubit held it before the `if`.
    pub(super) fn join(&mut self, start: &Checkpoint, arms: &[ArmEnd]) {
        let live_before = |index: u32| index < start.next && !start.freed.contains(&index);
        let free = |arm: &ArmEnd, index: u32| {
            arm.freed.contains(&index) || (!arm.taken.contains(&index) && !live_before(index))
        };
        self.freed = (0..self.next)
            .rev()
            .filter(|index| arms.iter().all(|arm| free(arm, *index)))
            .collect();
        self.taken.truncate(start.taken);
    }

    /// Return the index of each qubit of the `Qubit` value or register `value` to the free list.
    pub(super) fn free(&mut self, value: SSAValue) -> Result<(), UnknownQubit> {
        let indices = self.indices_of(value)?;
        self.freed.extend(indices);
        Ok(())
    }

    /// Return the index of each qubit of the `Qubit` value or register `value`.
    pub(super) fn indices_of(&self, value: SSAValue) -> Result<Vec<u32>, UnknownQubit> {
        let qubits = self.qubits(value)?;
        let unknown = || UnknownQubit(query::name(self.program, value));
        qubits
            .iter()
            .map(|qubit| self.indices.get(qubit).copied().ok_or_else(unknown))
            .collect()
    }

    /// Return the index of the qubit that the `Qubit` value `qubit` names.
    pub(super) fn index(&self, qubit: SSAValue) -> Result<u32, UnknownQubit> {
        let indices = self.indices_of(qubit)?;
        let unknown = || UnknownQubit(query::name(self.program, qubit));
        indices.first().copied().ok_or_else(unknown)
    }

    /// Return the qubits of the `Qubit` value or register `value`.
    fn qubits(&self, value: SSAValue) -> Result<Vec<QubitId>, UnknownQubit> {
        match self.addresses.of(value) {
            Address::Qubit(qubit) => Ok(vec![qubit]),
            Address::Register(qubits)
                if value
                    .expect_info(self.program)
                    .ty()
                    .as_array()
                    .is_some_and(|array| qubits.len() == array.len) =>
            {
                Ok(qubits)
            }
            _ => Err(UnknownQubit(query::name(self.program, value))),
        }
    }
}
