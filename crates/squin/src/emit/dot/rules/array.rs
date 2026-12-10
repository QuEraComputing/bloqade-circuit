//! Draw the statements of the array dialect and the vector dialect.
//!
//! The simple view draws no node for them. A qubit that `array.take` moves out
//! carries the label of its element, such as `r[1]`, so the next gate reads
//! `h r[1]`. `array.set` records that the element now ends at the last gate
//! on that qubit. The classical statements fold into expressions, such as
//! `bits[0]`.

use kirin::prelude::*;
use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::source::Source;
use crate::emit::dot::{DotEmitter, DotError, EmitDot, View};
use crate::ir::dialects::{array, vector};

/// Return the element key of the index `index` if the picture shows it as a number, such as `1`.
fn key(emitter: &DotEmitter<'_>, index: SSAValue) -> Option<String> {
    let text = emitter.text(index);
    text.parse::<u64>().is_ok().then_some(text)
}

/// Label the qubit with its element, such as `r[1]`, and keep the register drawing for the array with the hole.
impl<'a> Interpretable<DotEmitter<'a>, EmitDot> for array::Take {
    fn interpret(&self, emitter: &mut DotEmitter<'a>) -> Result<(), DotError> {
        if emitter.view == View::Full {
            emitter.node("array.take", &[]);
            return Ok(());
        }
        let register = emitter.source(self.vector);
        let from = match key(emitter, self.index) {
            Some(key) => register.element(&key),
            None => register.all(),
        };
        let label = format!("{}[{}]", register.text, emitter.text(self.index));
        emitter
            .sources
            .insert(self.result.into(), Source::new(label, from));
        emitter.sources.insert(self.array_out.into(), register);
        Ok(())
    }
}

/// Record that the element ends at the drawing of the qubit, or fold a classical set into an expression.
impl<'a> Interpretable<DotEmitter<'a>, EmitDot> for array::Set {
    fn interpret(&self, emitter: &mut DotEmitter<'a>) -> Result<(), DotError> {
        if emitter.view == View::Full || !self.typ.element.ty().is_linear() {
            let set = |texts: &[String]| format!("{} with [{}] = {}", texts[0], texts[1], texts[2]);
            emitter.fold("array.set", set);
            return Ok(());
        }
        let mut register = emitter.source(self.vector);
        let value = emitter.source(self.value).all();
        match key(emitter, self.index) {
            Some(key) => register.put(key, value),
            None => register.from.extend(value),
        }
        emitter.sources.insert(self.result.into(), register);
        Ok(())
    }
}

rules! {
    array::Splat => |this, emitter| emitter.fold("array.splat", |texts| format!("[{}; {}]", texts[0], this.typ.len));
    array::Get => |_this, emitter| emitter.fold("array.get", |texts| format!("{}[{}]", texts[0], texts[1]));
    array::And => |_this, emitter| emitter.fold("array.and", |texts| format!("{} and {}", texts[0], texts[1]));
    vector::New => |_this, emitter| emitter.fold("vector.new", |texts| format!("[{}]", texts.join(", ")));
    vector::ToMask => |this, emitter| emitter.fold("vector.to_mask", |texts| format!("mask({}, {})", texts[0], this.len));
    vector::Len => |_this, emitter| emitter.fold("vector.len", |texts| format!("len({})", texts[0]));
    vector::Get => |_this, emitter| emitter.fold("vector.get", |texts| format!("{}[{}]", texts[0], texts[1]));
    vector::Set => |_this, emitter| emitter.fold("vector.set", |texts| format!("{} with [{}] = {}", texts[0], texts[1], texts[2]));
}
