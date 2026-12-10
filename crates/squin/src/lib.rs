//! Define squin, a quantum circuit language with linear qubits and registers.
//!
//! A `Qubit` value names one qubit at one point in the program. Each
//! statement consumes its `Qubit` operands and returns their next values. A
//! register is an `Array[Qubit; n]`. `array.take` moves one qubit out of a
//! register and leaves a hole, and `array.set` moves it back.
//!
//! Every body is a dataflow graph. A kernel is one graph, and `if`, `for`
//! and `while` each own graphs. A measurement consumes its qubit and returns
//! a `Bool`, which is true for the outcome one. A lost atom reads as false.
//!
//! `ir` defines and queries programs, and it imports no other module.
//! `verify`, `rewrite` and `analysis` import only `ir`. `emit` reads the facts
//! of `analysis` and writes other formats. Each module owns the statement traits
//! that it asks and their implementations.
#![forbid(unsafe_code)]

pub mod analysis;
pub mod emit;
pub mod ir;
pub mod rewrite;
pub mod verify;

pub use ir::traits::{Pairs, Threads};
pub use ir::types::{
    ArithType, ArithValue, ArrayElement, ArrayType, Basis, PrimitiveType, QubitType, Scalar,
    SquinType, VectorType,
};
pub use ir::{Program, Squin, SquinStage};
pub use verify::{Rule, Violation, verify};
