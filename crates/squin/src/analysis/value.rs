//! Name the operations that the squin rules need from a value domain.

use kirin::prelude::Statement;

/// Give the squin forward rules the values of qubits and registers.
///
/// A gate needs no operation here, because its output wire carries the qubit
/// of its input wire. A `tensor.update` reads each selected element and puts
/// each yield back at its index.
pub trait QuantumValue: Sized {
    /// Return the qubit at `offset` of the allocation `site`.
    ///
    /// An abstract engine can run a statement more than once. The site and the
    /// offset name the qubit, so each run gives the same value.
    fn qubit(site: Statement, offset: u32) -> Self;

    /// Return the register that the statement `site` allocates with `size` qubits.
    fn allocated_register(site: Statement, size: &Self) -> Self;

    /// Return the qubit at `index` of `register`.
    fn element(register: &Self, index: &Self) -> Self;

    /// Put `value` at `index` of `register`, and return the new register.
    ///
    /// A `tensor.update` uses this rule for each cell. If the domain does not
    /// know the index, the result is `register`, because the ppvm emitter
    /// checks that a run-time cell gets back the qubit of its port.
    fn updated(register: &Self, index: &Self, value: Self) -> Self;

    /// Return the register that holds `wires` in order.
    fn packed(wires: Vec<Self>) -> Self;

    /// Return the elements of `register` before `index`, and the other elements.
    fn split_at(register: &Self, index: &Self) -> (Self, Self);

    /// Return the register of the elements of `first` and then of `second`.
    fn concatenated(first: &Self, second: &Self) -> Self;

    /// Return the number of qubits of `register`.
    fn length(register: &Self) -> Self;

    /// Track a tensor offset when the domain knows the coordinates.
    fn tensor_offset(_shape: crate::Shape, _coordinates: &[Self]) -> Self {
        Self::untracked()
    }

    /// Return a value that the domain does not track, such as a measurement result.
    fn untracked() -> Self;
}
