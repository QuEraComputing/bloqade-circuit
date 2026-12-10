//! Define the basis of a measurement.

use std::fmt;

use kirin::parsers::chumsky::prelude::*;
use kirin::parsers::{BoxedParser, DirectlyParsable, HasParser, Token, TokenInput};
use kirin::pretty::PrettyPrintViaDisplay;

/// Name the Pauli basis that a measurement reads.
///
/// `Z` reads the computational basis. `X` reads the basis of `|+>` and `|->`.
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Basis {
    #[default]
    Z,
    X,
}

impl fmt::Display for Basis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Basis::Z => write!(f, "Z"),
            Basis::X => write!(f, "X"),
        }
    }
}

impl DirectlyParsable for Basis {}
impl PrettyPrintViaDisplay for Basis {}

impl<'t> HasParser<'t> for Basis {
    type Output = Self;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self> {
        select! {
            Token::Identifier("Z") => Basis::Z,
            Token::Identifier("X") => Basis::X,
        }
        .labelled("measurement basis, Z or X")
        .boxed()
    }
}

impl kirin::prelude::Placeholder for Basis {
    fn placeholder() -> Self {
        Basis::Z
    }
}
