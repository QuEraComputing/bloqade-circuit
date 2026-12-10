//! Draw the register statements.

use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::{DotEmitter, DotError, EmitDot};
use crate::ir::dialects::register::*;

rules! {
    AllocRegister => |this, emitter| emitter.node(&format!("alloc_register({})", this.size), &[]);
    FreeRegister => |_this, emitter| emitter.hide("free_register", None);
    Pack => |_this, emitter| emitter.node("pack", &[]);
    Split => |this, emitter| emitter.node(&format!("split({})", this.index), &[]);
    Join => |_this, emitter| emitter.node("join", &[]);
    LengthOf => |_this, emitter| emitter.node("length", &[]);
    MeasureRegister => |this, emitter| emitter.node(&format!("measure_register {}", this.basis), &[]);
}
