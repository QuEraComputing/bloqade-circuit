//! Parse and print `tensor.update`, whose cells group their coordinates in tuples.
//!
//! Each tensor comes with its cells, and the extra inputs follow in
//! parentheses: `tensor.update %a [(%i)], %b [(%j)] (%c) do ... -> A, B, Wire`.
//! The results hold one tensor result for each tensor, then the extra results.

use super::*;
use kirin::parsers::chumsky::prelude::*;
use kirin::parsers::{
    BoxedParser, ChumskyError, DirectlyParsable, EmitContext, EmitError, HasDialectEmitIR,
    HasDialectParser, HasParserEmitIR, ParseEmit, RecursiveParser, Token, TokenInput, parse_ast,
};

/// Hold each tensor name with the names of the coordinates of its cells, such as `%a [(%r, %c)], %b [(%s, %d)]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GroupNames(Vec<(String, Vec<Vec<String>>)>);

impl DirectlyParsable for GroupNames {}

impl<'t> HasParser<'t> for GroupNames {
    type Output = Self;

    fn parser<I: TokenInput<'t>>() -> BoxedParser<'t, I, Self::Output> {
        let name = select! { Token::SSAValue(name) => name.to_owned() };
        let tuple = name
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LParen), just(Token::RParen));
        let cells = tuple
            .separated_by(just(Token::Comma))
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LBracket), just(Token::RBracket));
        name.then(cells)
            .separated_by(just(Token::Comma))
            .at_least(1)
            .collect::<Vec<_>>()
            .map(GroupNames)
            .boxed()
    }
}

/// Parse the tuple boundaries before packing the tensors and coordinates into Kirin's operand lists.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser)]
#[kirin(type = SquinType)]
#[chumsky(format = "$tensor.update {groups}[ ({inputs})] do {body} -> {results:type}")]
pub struct UpdateSyntax {
    groups: GroupNames,
    inputs: Vec<SSAValue>,
    body: DiGraph,
    results: Vec<ResultValue>,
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
        let count = syntax.groups.0.len();
        if syntax.results.len() < count {
            return Err(EmitError::Custom(
                "A tensor update needs one result for each tensor.".into(),
            ));
        }
        let mut results = syntax.results;
        let outputs = results.split_off(count);
        let mut selected = Vec::new();
        for ((tensor, cells), result) in syntax.groups.0.into_iter().zip(&results) {
            let shape = ctx.stage.ssa_arena()[SSAValue::from(*result)]
                .ty()
                .and_then(|ty| ty.as_tensor())
                .ok_or_else(|| {
                    EmitError::Custom("A tensor update needs a tensor result type.".into())
                })?
                .shape;
            let tensor = ctx.resolve_ssa(&tensor)?;
            let cells = cells
                .iter()
                .map(|names| {
                    names
                        .iter()
                        .map(|name| ctx.resolve_ssa(name))
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?;
            selected.push((tensor, shape, cells));
        }
        Self::from_cells(selected, syntax.body, results, (syntax.inputs, outputs))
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
        let groups = self.selections().into_iter().map(|selection| {
            let cells: Vec<_> = selection.cells().map(tuple).collect();
            doc.print_ssa_ref(selection.tensor)
                + doc.text(" [")
                + doc.intersperse(cells, doc.text(", "))
                + doc.text("]")
        });
        let groups: Vec<_> = groups.collect();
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
        let types = self
            .results
            .iter()
            .chain(&self.outputs)
            .map(|result| doc.print_ssa_type(*result));
        doc.text(name)
            + doc.space()
            + doc.intersperse(groups, doc.text(", "))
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
