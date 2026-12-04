//! Draw the register statements.
//!
//! The simple view hides a `borrow` and its `release`. The borrowed wire
//! shows as `r[i]` in the label of each gate on it, and the register after
//! the `release` starts at those gates.

use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::source::Source;
use crate::emit::dot::{DotEmitter, DotError, EmitDot, View};
use crate::ir::Language;
use crate::ir::dialects::register::*;

rules! {
    AllocRegister => |this, emitter| emitter.node("alloc_register", &[this.size]);
    FreeRegister => |_this, emitter| emitter.hide("free_register", None);
    Pack => |_this, emitter| emitter.node("pack", &[]);
    Split => |this, emitter| emitter.node("split", &[this.index]);
    Join => |_this, emitter| emitter.node("join", &[]);
    LengthOf => |_this, emitter| emitter.node("length", &[]);
    MeasureRegister => |_this, emitter| emitter.node("measure_register", &[]);
    Borrow => |this, emitter| borrow(emitter, this);
    Release => |this, emitter| release(emitter, this);
    Replace => |this, emitter| emitter.node("replace", &[this.index]);
}

/// Hide a `borrow` in the simple view: the wire shows as `r[i]` and starts at the last node of that element.
///
/// The slot keeps the index text, so the `release` knows which element it puts back.
fn borrow<L: Language>(emitter: &mut DotEmitter<'_, L>, borrow: &Borrow) {
    if emitter.view == View::Full {
        return emitter.node("borrow", &[]);
    }
    let register = emitter.source(borrow.register);
    let index = emitter.text(borrow.index);
    let wire = Source::new(
        format!("{}[{index}]", register.text),
        register.element(&index),
    );
    let slot = Source::new(index, Vec::new());
    emitter.sources.insert(borrow.register_out.into(), register);
    emitter.sources.insert(borrow.slot.into(), slot);
    emitter.sources.insert(borrow.wire.into(), wire);
}

/// Hide a `release` in the simple view: the register records the last node of the element that comes back.
fn release<L: Language>(emitter: &mut DotEmitter<'_, L>, release: &Release) {
    if emitter.view == View::Full {
        return emitter.node("release", &[]);
    }
    let mut register = emitter.source(release.register);
    let index = emitter.text(release.slot);
    register.put(index, emitter.source(release.wire).all());
    emitter
        .sources
        .insert(release.register_out.into(), register);
}
