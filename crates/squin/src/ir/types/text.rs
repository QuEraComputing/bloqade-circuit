//! Parse and print squin types in the Kirin text format.

use kirin::parsers::chumsky::prelude::*;
use kirin::parsers::{BoxedParser, DirectlyParsable, HasParser, Token, TokenInput};
use kirin::pretty::PrettyPrintViaDisplay;
use kirin_arith::ArithType;

use super::{Element, Length, Shape, SquinType, TensorType, Tuple};

impl DirectlyParsable for SquinType {}

impl PrettyPrintViaDisplay for SquinType {}

impl<'t> HasParser<'t> for SquinType {
    type Output = SquinType;

    fn parser<I>() -> BoxedParser<'t, I, Self::Output>
    where
        I: TokenInput<'t>,
    {
        let count = select! { Token::Int(text) => text };
        let lent = just(Token::Semicolon)
            .ignore_then(just(Token::Identifier("lent")))
            .ignore_then(just(Token::Equal))
            .ignore_then(count)
            .try_map(|text: &str, span| {
                text.parse::<u32>()
                    .map_err(|_| Rich::custom(span, "a lent count is a nonnegative integer"))
            });
        let open = just(Token::LBracket);
        let close = just(Token::RBracket);

        let scalar = select! {
            Token::Identifier("Any") => SquinType::Any,
            Token::Identifier("Bottom") => SquinType::Bottom,
            Token::Identifier("Int") => SquinType::Number(ArithType::I64),
            Token::Identifier("Float") => SquinType::Number(ArithType::F64),
            Token::Identifier("Bool") => SquinType::Bool,
            Token::Identifier("MeasurementResult") => SquinType::MeasurementResult,
            Token::Identifier("Wire") => SquinType::Wire,
            Token::Identifier("Slot") => SquinType::Slot,
        };
        let element = ArithType::parser()
            .map(Element::Number)
            .or(select! {
                Token::Identifier("Int") => Element::Number(ArithType::I64),
                Token::Identifier("Float") => Element::Number(ArithType::F64),
                Token::Identifier("Wire") => Element::Wire,
                Token::Identifier("Bool") => Element::Bool,
                Token::Identifier("MeasurementResult") => Element::MeasurementResult,
            })
            .labelled("tensor element type");
        let shape = Shape::parser();
        let tensor = just(Token::Identifier("Tensor"))
            .ignore_then(
                element
                    .then_ignore(just(Token::Semicolon))
                    .then(shape)
                    .then(lent.or_not())
                    .delimited_by(open, close),
            )
            .try_map(|((element, shape), lent), span| {
                if lent.is_some() && element != Element::Wire {
                    return Err(Rich::custom(span, "Only wire tensors can lend an element."));
                }
                Ok(SquinType::Tensor(TensorType {
                    element,
                    shape,
                    lent: lent.unwrap_or(0),
                }))
            });
        let number = ArithType::parser().map(SquinType::Number);
        let single = choice((number, scalar, tensor));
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

/// Parse the length of one axis, such as `3` or `?`.
fn axis<'t, I: TokenInput<'t>>() -> BoxedParser<'t, I, Length> {
    select! { Token::Int(text) => text }
        .try_map(|text: &str, span| {
            text.parse()
                .map(Length::Known)
                .map_err(|_| Rich::custom(span, "a length is a nonnegative integer"))
        })
        .or(just(Token::QuestionMark).to(Length::Any))
        .labelled("length")
        .boxed()
}

impl DirectlyParsable for Shape {}
impl PrettyPrintViaDisplay for Shape {}

impl<'t> HasParser<'t> for Shape {
    type Output = Self;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self> {
        axis()
            .separated_by(just(Token::Comma))
            .at_least(1)
            .collect::<Vec<_>>()
            .try_map(|dims, span| Shape::new(&dims).map_err(|error| Rich::custom(span, error)))
            .boxed()
    }
}
