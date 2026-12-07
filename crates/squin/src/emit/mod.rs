//! Write squin programs in the formats of other tools.
//!
//! An emitter reads the IR and the facts of an analysis. It walks each graph
//! in dependency order and writes one instruction for each quantum statement.
//! `ppvm` writes programs for QuEra's ppvm. `dot` draws a kernel as a
//! Graphviz graph, and it reads the IR only.

pub mod dot;
pub mod ppvm;
mod qubits;

use kirin::prelude::*;
use kirin_function::{CallLike, CallNamed};

use crate::ir::types::SquinType;

/// Return the text of the callee of `call`, such as `@prep`.
pub(crate) fn callee<L: Dialect>(stage: &StageInfo<L>, call: &CallNamed<SquinType>) -> String {
    let symbol = call.target();
    match stage.symbol_table().resolve(symbol) {
        Some(name) => format!("@{name}"),
        None => format!("{symbol:?}"),
    }
}

/// Implement an emitter rule for each kind of Kirin call that returns the error `$error`.
///
/// ppvm gives each qubit one fixed index per statement, so it needs a
/// kernel without calls. `rewrite::inline` copies each callee into its caller.
macro_rules! inline_first {
    ($emitter:ident, $key:ty, $error:ident) => {
        impl<'a> kirin_interpreter::dialect::Interpretable<$emitter<'a>, $key>
            for kirin_function::CallNamed<$crate::ir::types::SquinType>
        {
            fn interpret(&self, emitter: &mut $emitter<'a>) -> Result<(), $error> {
                let callee = $crate::emit::callee(emitter.program, self);
                let what = format!("the call of {callee}. Run `rewrite::inline` on the stage first");
                Err($error::Unsupported(what))
            }
        }
        $crate::emit::inline_first!(@other $emitter, $key, $error, CallFunction, CallStaged, CallSpecialized);
    };
    (@other $emitter:ident, $key:ty, $error:ident, $($call:ident),+) => {$(
        impl<'a> kirin_interpreter::dialect::Interpretable<$emitter<'a>, $key>
            for kirin_function::$call<$crate::ir::types::SquinType>
        {
            fn interpret(&self, _emitter: &mut $emitter<'a>) -> Result<(), $error> {
                let what = "a call. Run `rewrite::inline` on the stage first".to_string();
                Err($error::Unsupported(what))
            }
        }
    )+};
}

pub(crate) use inline_first;

/// Return the row-major offset of each cell of `update`, or describe why the emitter cannot know them.
fn tensor_offsets(
    update: &crate::ir::dialects::tensor::TensorUpdate,
    addresses: &crate::analysis::address::Addresses<'_>,
) -> Result<Vec<usize>, String> {
    let mut seen = std::collections::HashSet::new();
    update
        .cells()
        .map(|cell| {
            let coordinates =
                cell.iter()
                    .map(|value| match addresses.of(*value) {
                        crate::analysis::address::Address::Int(i) => u64::try_from(i)
                            .map_err(|_| format!("a negative tensor coordinate {i}")),
                        _ => Err(String::from(
                            "a tensor update with coordinates unknown at compile time",
                        )),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
            let shape = update.shape;
            let offset = shape.offset(&coordinates).ok_or_else(|| {
                format!("tensor coordinates {coordinates:?} outside shape {shape}")
            })?;
            if !seen.insert(offset) {
                return Err(format!(
                    "a tensor update that selects cell {coordinates:?} twice"
                ));
            }
            usize::try_from(offset)
                .map_err(|_| format!("a tensor offset {offset} that exceeds the address range"))
        })
        .collect()
}
