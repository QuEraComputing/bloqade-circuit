//! Parse and print `tensor.update`, whose cells group their coordinates in tuples.
//!
//! The extra inputs follow the cells in parentheses, and the extra results
//! follow the tensor result: `tensor.update %r [(%i)] (%a) do ... -> T, Wire`.

use super::*;
use kirin::parsers::chumsky::prelude::*;
use kirin::parsers::{
    BoxedParser, ChumskyError, DirectlyParsable, EmitContext, EmitError, HasDialectEmitIR,
    HasDialectParser, HasParserEmitIR, ParseEmit, RecursiveParser, Token, TokenInput, parse_ast,
};

/// Hold the names of the coordinates of each cell, such as `[(%r, %c), (%s, %d)]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CellNames(Vec<Vec<String>>);

impl DirectlyParsable for CellNames {}

impl<'t> HasParser<'t> for CellNames {
    type Output = Self;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self::Output> {
        let list = select! { Token::SSAValue(name) => name.to_owned() }
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LParen), just(Token::RParen));
        list.separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LBracket), just(Token::RBracket))
            .map(CellNames)
            .boxed()
    }
}

/// Parse the tuple boundaries before packing the coordinates into Kirin's operand list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser)]
#[kirin(type = SquinType)]
#[chumsky(
    format = "$tensor.update {tensor} {cells}[ ({inputs})] do {body} -> {result:type}[, {outputs:type}]"
)]
pub struct UpdateSyntax {
    tensor: SSAValue,
    cells: CellNames,
    inputs: Vec<SSAValue>,
    body: DiGraph,
    result: ResultValue,
    outputs: Vec<ResultValue>,
}

impl<'t> HasDialectParser<'t> for TensorUpdate {
    type Output<T: Clone + PartialEq + 't, L: Clone + PartialEq + 't> =
        <UpdateSyntax as HasDialectParser<'t>>::Output<T, L>;

    fn namespaced_parser<
        I: TokenInput<'t>,
        T: Clone + PartialEq + 't,
        L: Clone + PartialEq + 't,
    >(
        language: RecursiveParser<'t, I, L>,
        namespace: &[&'static str],
    ) -> BoxedParser<'t, I, Self::Output<T, L>> {
        UpdateSyntax::namespaced_parser::<I, T, L>(language, namespace)
    }
}

impl<'t, L: Dialect<Type = SquinType>, A: Clone + PartialEq + 't> HasDialectEmitIR<'t, L, A>
    for TensorUpdate
{
    fn emit_output<T: Clone + PartialEq + 't, F>(
        output: &Self::Output<T, A>,
        ctx: &mut EmitContext<'_, L>,
        emit: &F,
    ) -> Result<Self, EmitError>
    where
        F: for<'ctx> Fn(&A, &mut EmitContext<'ctx, L>) -> Result<Statement, EmitError>,
    {
        let syntax = UpdateSyntax::emit_output(output, ctx, emit)?;
        let resolve = |names: Vec<String>, ctx: &mut EmitContext<'_, L>| {
            names
                .iter()
                .map(|name| ctx.resolve_ssa(name))
                .collect::<Result<Vec<_>, _>>()
        };
        let shape = ctx.stage.ssa_arena()[SSAValue::from(syntax.result)]
            .ty()
            .and_then(|ty| ty.as_tensor())
            .ok_or_else(|| EmitError::Custom("A tensor update needs a tensor result type.".into()))?
            .shape;
        let cells = syntax
            .cells
            .0
            .into_iter()
            .map(|names| resolve(names, ctx))
            .collect::<Result<Vec<_>, _>>()?;
        let extra = (syntax.inputs, syntax.outputs);
        Self::from_cells(
            syntax.tensor,
            shape,
            cells,
            syntax.body,
            syntax.result,
            extra,
        )
        .map_err(EmitError::Custom)
    }
}

impl PrettyPrint for TensorUpdate {
    fn namespaced_pretty_print<'a, L: Dialect + PrettyPrint>(
        &self,
        doc: &'a Document<'a, L>,
        namespace: &[&str],
    ) -> ArenaDoc<'a>
    where
        L::Type: std::fmt::Display,
    {
        let tuple = |cell: &[SSAValue]| {
            doc.text("(")
                + doc.intersperse(cell.iter().map(|v| doc.print_ssa_ref(*v)), doc.text(", "))
                + doc.text(")")
        };
        let cells = doc.text("[")
            + doc.intersperse(self.cells().map(tuple), doc.text(", "))
            + doc.text("]");
        let name = namespace
            .iter()
            .copied()
            .chain(["tensor.update"])
            .collect::<Vec<_>>()
            .join(".");
        let inputs = match self.inputs.is_empty() {
            true => doc.nil(),
            false => {
                let names = self.inputs.iter().map(|v| doc.print_ssa_ref(*v));
                doc.text(" (") + doc.intersperse(names, doc.text(", ")) + doc.text(")")
            }
        };
        let types = std::iter::once(self.result)
            .chain(self.outputs.iter().copied())
            .map(|result| doc.print_ssa_type(result));
        doc.text(name)
            + doc.space()
            + doc.print_ssa_ref(self.tensor)
            + doc.space()
            + cells
            + inputs
            + doc.text(" do ")
            + doc.print_digraph(&self.body)
            + doc.text(" -> ")
            + doc.intersperse(types, doc.text(", "))
    }
}

impl<'t> HasParser<'t> for TensorUpdate {
    type Output = <UpdateSyntax as HasParser<'t>>::Output;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self::Output> {
        UpdateSyntax::parser()
    }
}

impl<'t> HasParserEmitIR<'t> for TensorUpdate {
    fn emit_parsed(
        parsed: &Self::Output,
        ctx: &mut EmitContext<'_, Self>,
    ) -> Result<Statement, EmitError> {
        let update = Self::emit_output(&parsed.0, ctx, &Self::emit_parsed)?;
        Ok(ctx.stage.statement().definition(update).new())
    }
}

impl ParseEmit for TensorUpdate {
    fn parse_and_emit(
        input: &str,
        ctx: &mut EmitContext<'_, Self>,
    ) -> Result<Statement, ChumskyError> {
        Self::emit_parsed(&parse_ast::<Self>(input)?, ctx).map_err(ChumskyError::Emit)
    }
}
