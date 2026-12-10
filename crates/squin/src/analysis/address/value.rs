//! Define the address lattice and its quantum operations.

use kirin::prelude::Statement;

use crate::analysis::QuantumValue;

/// Name one qubit by the statement that allocates it and its position there.
///
/// `alloc` allocates the qubit at offset 0, and `alloc_register` allocates one
/// qubit at each offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QubitId {
    pub site: Statement,
    pub offset: u32,
}

/// Hold what the analysis knows about one value.
///
/// The lattice is flat: two different facts join to `Top`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Address {
    /// No execution reaches the value.
    Bottom,
    /// The value is this integer in every execution.
    Int(i64),
    /// The value is this truth value in every execution.
    Bool(bool),
    /// The `Qubit` value names this qubit.
    Qubit(QubitId),
    /// The register holds these qubits in element order.
    Register(Vec<QubitId>),
    /// The analysis does not know the value.
    Top,
}

impl Address {
    /// Return the qubit of a `Qubit` fact.
    pub fn qubit(&self) -> Option<QubitId> {
        match self {
            Address::Qubit(qubit) => Some(*qubit),
            _ => None,
        }
    }

    /// Return the qubits of a register fact.
    pub fn qubits(&self) -> Option<&[QubitId]> {
        match self {
            Address::Register(qubits) => Some(qubits),
            _ => None,
        }
    }

    /// Return the element of `register` at the integer `index`.
    fn position(register: &Self, index: &Self) -> Option<(Vec<QubitId>, usize)> {
        match (register, index) {
            (Address::Register(qubits), Address::Int(index)) => {
                let position = usize::try_from(*index).ok()?;
                (position < qubits.len()).then(|| (qubits.clone(), position))
            }
            _ => None,
        }
    }
}

impl QuantumValue for Address {
    fn qubit(site: Statement, offset: u32) -> Self {
        Address::Qubit(QubitId { site, offset })
    }

    fn allocated_register(site: Statement, size: usize) -> Self {
        match u32::try_from(size) {
            Ok(size) => {
                Address::Register((0..size).map(|offset| QubitId { site, offset }).collect())
            }
            Err(_) => Address::Top,
        }
    }

    fn element(register: &Self, index: &Self) -> Self {
        match Address::position(register, index) {
            Some((qubits, position)) => Address::Qubit(qubits[position]),
            None => Address::Top,
        }
    }

    fn updated(register: &Self, index: &Self, value: Self) -> Self {
        match (Address::position(register, index), value) {
            (Some((mut qubits, position)), Address::Qubit(qubit)) => {
                qubits[position] = qubit;
                Address::Register(qubits)
            }
            (Some(_), _) => Address::Top,
            (None, _) => register.clone(),
        }
    }

    fn packed(qubits: Vec<Self>) -> Self {
        let qubits = qubits.iter().map(Address::qubit);
        qubits
            .collect::<Option<Vec<_>>>()
            .map_or(Address::Top, Address::Register)
    }

    fn split_at(register: &Self, index: usize) -> (Self, Self) {
        match register {
            Address::Register(qubits) if index <= qubits.len() => {
                let (before, after) = qubits.split_at(index);
                (
                    Address::Register(before.to_vec()),
                    Address::Register(after.to_vec()),
                )
            }
            _ => (Address::Top, Address::Top),
        }
    }

    fn concatenated(first: &Self, second: &Self) -> Self {
        match (first, second) {
            (Address::Register(first), Address::Register(second)) => {
                Address::Register(first.iter().chain(second).copied().collect())
            }
            _ => Address::Top,
        }
    }

    fn length(register: &Self) -> Self {
        match register {
            Address::Register(qubits) => Address::Int(qubits.len() as i64),
            _ => Address::Top,
        }
    }

    fn untracked() -> Self {
        Address::Top
    }
}
