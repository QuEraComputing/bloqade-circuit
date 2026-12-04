//! Define the statements of each squin dialect.
//!
//! A file holds the statements of one dialect and the traits that describe
//! their shape. Every body is a dataflow graph: the kernel holds one, and
//! each control flow statement holds one or two. The type rules live in
//! `verify::typing`, and the forward rules live in `analysis::semantics`.

pub mod control;
mod from_kirin;
pub mod gate;
pub mod kernel;
pub mod measurement;
pub mod noise;
pub mod qubit;
pub mod register;
pub mod tensor;
