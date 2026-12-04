//! Draw Kirin's constants, arithmetic, comparisons and bitwise statements, and the array statements.
//!
//! The simple view folds each of them into an expression, such as `n - 1`,
//! that the labels of the statements that read the result show.

use kirin_arith::{Arith, ArithValue};
use kirin_bitwise::Bitwise;
use kirin_cmp::Cmp;
use kirin_constant::Constant;
use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::{DotEmitter, DotError, EmitDot};
use crate::ir::Language;
use crate::ir::dialects::tensor::{Get, Len, New, Offset, Set};
use crate::ir::types::{Scalar, SquinType};

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Constant<Scalar, SquinType> {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        let literal = match self.value {
            Scalar::Number(ArithValue::I64(value)) => value.to_string(),
            Scalar::Number(ArithValue::F64(value)) => value.to_string(),
            Scalar::Bool(value) => value.to_string(),
            ref other => format!("{other:?}"),
        };
        emitter.constant(literal);
        Ok(())
    }
}

/// Fold a statement with one operand, such as `neg`, into `symbol` and the operand text.
fn prefix<L: Language>(emitter: &mut DotEmitter<'_, L>, name: &str, symbol: &str) {
    emitter.fold(name, |texts| format!("{symbol}{}", texts[0]));
}

/// Fold a statement with two operands, such as `add`, into the operand texts joined by `symbol`.
fn infix<L: Language>(emitter: &mut DotEmitter<'_, L>, name: &str, symbol: &str) {
    emitter.fold(name, |texts| format!("{} {symbol} {}", texts[0], texts[1]));
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Arith<SquinType> {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        match self {
            Arith::Add { .. } => infix(emitter, "add", "+"),
            Arith::Sub { .. } => infix(emitter, "sub", "-"),
            Arith::Mul { .. } => infix(emitter, "mul", "*"),
            Arith::Div { .. } => infix(emitter, "div", "/"),
            Arith::Rem { .. } => infix(emitter, "rem", "%"),
            Arith::Neg { .. } => prefix(emitter, "neg", "-"),
            _ => emitter.node("arith", &[]),
        }
        Ok(())
    }
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Cmp<SquinType> {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        match self {
            Cmp::Eq { .. } => infix(emitter, "eq", "=="),
            Cmp::Ne { .. } => infix(emitter, "ne", "!="),
            Cmp::Lt { .. } => infix(emitter, "lt", "<"),
            Cmp::Le { .. } => infix(emitter, "le", "<="),
            Cmp::Gt { .. } => infix(emitter, "gt", ">"),
            Cmp::Ge { .. } => infix(emitter, "ge", ">="),
            _ => emitter.node("cmp", &[]),
        }
        Ok(())
    }
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Bitwise<SquinType> {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        match self {
            Bitwise::And { .. } => infix(emitter, "and", "and"),
            Bitwise::Or { .. } => infix(emitter, "or", "or"),
            Bitwise::Xor { .. } => infix(emitter, "xor", "xor"),
            Bitwise::Not { .. } => prefix(emitter, "not", "not "),
            Bitwise::Shl { .. } => infix(emitter, "shl", "<<"),
            Bitwise::Shr { .. } => infix(emitter, "shr", ">>"),
            _ => emitter.node("bitwise", &[]),
        }
        Ok(())
    }
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for New {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        emitter.fold("tensor.new", |texts| format!("[{}]", texts.join(", ")));
        Ok(())
    }
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Get {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        emitter.fold("tensor.get", |texts| format!("{}[{}]", texts[0], texts[1]));
        Ok(())
    }
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Set {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        let set = |texts: &[String]| format!("{} with [{}] = {}", texts[0], texts[1], texts[2]);
        emitter.fold("tensor.set", set);
        Ok(())
    }
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Len {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        emitter.fold("tensor.len", |texts| format!("len({})", texts[0]));
        Ok(())
    }
}

impl<'a, L: Language> Interpretable<DotEmitter<'a, L>, EmitDot> for Offset {
    fn interpret(&self, emitter: &mut DotEmitter<'a, L>) -> Result<(), DotError> {
        emitter.fold("tensor.offset", |texts| {
            format!("offset({}, [{}])", self.shape, texts.join(", "))
        });
        Ok(())
    }
}
