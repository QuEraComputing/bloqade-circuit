//! Parse and print squin types in the Kirin text format.

use kirin::parsers::chumsky::prelude::*;
use kirin::parsers::{BoxedParser, DirectlyParsable, HasParser, Token, TokenInput};
use kirin::pretty::PrettyPrintViaDisplay;
use kirin_arith::ArithType;

use super::{ArrayElement, ArrayType, PrimitiveType, SquinType, Tuple, VectorType};

impl DirectlyParsable for SquinType {}

impl PrettyPrintViaDisplay for SquinType {}

impl<'t> HasParser<'t> for SquinType {
    type Output = SquinType;

    fn parser<I>() -> BoxedParser<'t, I, Self::Output>
    where
        I: TokenInput<'t>,
    {
        let open = just(Token::LBracket);
        let close = just(Token::RBracket);

        let scalar = select! {
            Token::Identifier("Any") => SquinType::Any,
            Token::Identifier("Bottom") => SquinType::Bottom,
            Token::Identifier("Int") => SquinType::Number(ArithType::I64),
            Token::Identifier("Float") => SquinType::Number(ArithType::F64),
            Token::Identifier("Bool") => SquinType::Bool,
            Token::Identifier("Qubit") => SquinType::Qubit,
        };
        let primitive = ArithType::parser()
            .map(PrimitiveType::Number)
            .or(select! {
                Token::Identifier("Int") => PrimitiveType::Number(ArithType::I64),
                Token::Identifier("Float") => PrimitiveType::Number(ArithType::F64),
                Token::Identifier("Bool") => PrimitiveType::Bool,
            })
            .labelled("primitive type");
        let element = just(Token::Identifier("Qubit"))
            .to(ArrayElement::QUBIT)
            .or(primitive.clone().map(ArrayElement::Primitive))
            .labelled("element type");
        let array = just(Token::Identifier("Array"))
            .ignore_then(
                element
                    .clone()
                    .then_ignore(just(Token::Semicolon))
                    .then(axis())
                    .delimited_by(open.clone(), close.clone()),
            )
            .map(|(element, len)| SquinType::Array(ArrayType { element, len }));
        let vector = just(Token::Identifier("Vector"))
            .ignore_then(primitive.delimited_by(open, close))
            .map(|element| SquinType::Vector(VectorType { element }));
        let number = ArithType::parser().map(SquinType::Number);
        let single = choice((number, scalar, array, vector));
        // A tuple holds no tuple, so its elements use the parser of a single type.
        let tuple = single
            .clone()
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LParen), just(Token::RParen))
            .map(|elements| SquinType::Tuple(Tuple::new(elements)));
        single.or(tuple).labelled("type").boxed()
    }
}

/// Parse the length of an array, such as `3`.
fn axis<'t, I: TokenInput<'t>>() -> BoxedParser<'t, I, usize> {
    select! { Token::Int(text) => text }
        .try_map(|text: &str, span| {
            text.parse()
                .map_err(|_| Rich::custom(span, "a length is a nonnegative integer"))
        })
        .labelled("length")
        .boxed()
}

impl DirectlyParsable for ArrayType {}
impl PrettyPrintViaDisplay for ArrayType {}

impl<'t> HasParser<'t> for ArrayType {
    type Output = Self;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self> {
        SquinType::parser()
            .try_map(|ty, span| {
                ty.as_array()
                    .ok_or_else(|| Rich::custom(span, "an array type, such as Array[Qubit; 2]"))
            })
            .boxed()
    }
}

impl DirectlyParsable for VectorType {}
impl PrettyPrintViaDisplay for VectorType {}

impl<'t> HasParser<'t> for VectorType {
    type Output = Self;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self> {
        SquinType::parser()
            .try_map(|ty, span| match ty {
                SquinType::Vector(vector) => Ok(vector),
                _ => Err(Rich::custom(span, "a vector type, such as Vector[Int]")),
            })
            .boxed()
    }
}
