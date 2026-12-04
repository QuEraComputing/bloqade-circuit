use super::*;
use kirin::parsers::chumsky::prelude::*;
use kirin::parsers::{
    BoxedParser, ChumskyError, DirectlyParsable, EmitContext, EmitError, HasDialectEmitIR,
    HasDialectParser, HasParserEmitIR, ParseEmit, RecursiveParser, Token, TokenInput, parse_ast,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CellNames {
    Coordinates(Vec<Vec<String>>),
    Offsets(Vec<String>),
}

impl DirectlyParsable for CellNames {}

impl<'t> HasParser<'t> for CellNames {
    type Output = Self;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self::Output> {
        let list = select! { Token::SSAValue(name) => name.to_owned() }
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LParen), just(Token::RParen));
        list.clone()
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LBracket), just(Token::RBracket))
            .map(CellNames::Coordinates)
            .or(list.map(CellNames::Offsets))
            .boxed()
    }
}

/// Parse the tuple boundaries before packing the coordinates into Kirin's operand list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser)]
#[kirin(type = SquinType)]
#[chumsky(format = "$tensor.update {tensor} {cells} do {body} -> {result:type}")]
pub struct UpdateSyntax {
    tensor: SSAValue,
    cells: CellNames,
    body: DiGraph,
    result: ResultValue,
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
        match syntax.cells {
            CellNames::Offsets(names) => Ok(Self::new_tensor_update(
                syntax.tensor,
                resolve(names, ctx)?,
                syntax.body,
                syntax.result,
            )),
            CellNames::Coordinates(cells) => {
                let shape = ctx.stage.ssa_arena()[SSAValue::from(syntax.result)]
                    .ty()
                    .and_then(|ty| ty.as_tensor())
                    .ok_or_else(|| {
                        EmitError::Custom("A tensor update needs a tensor result type.".into())
                    })?
                    .shape;
                let cells = cells
                    .into_iter()
                    .map(|names| resolve(names, ctx))
                    .collect::<Result<Vec<_>, _>>()?;
                Self::from_cells(syntax.tensor, shape, cells, syntax.body, syntax.result)
                    .map_err(EmitError::Custom)
            }
        }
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
        let cells = match self.shape {
            Some(_) => {
                doc.text("[")
                    + doc.intersperse(self.cells().map(tuple), doc.text(", "))
                    + doc.text("]")
            }
            None => tuple(&self.indices),
        };
        let name = namespace
            .iter()
            .copied()
            .chain(["tensor.update"])
            .collect::<Vec<_>>()
            .join(".");
        doc.text(name)
            + doc.space()
            + doc.print_ssa_ref(self.tensor)
            + doc.space()
            + cells
            + doc.text(" do ")
            + doc.print_digraph(&self.body)
            + doc.text(" -> ")
            + doc.print_ssa_type(self.result)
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
