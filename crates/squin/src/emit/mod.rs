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
