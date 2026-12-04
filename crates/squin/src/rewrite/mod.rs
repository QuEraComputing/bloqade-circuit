//! Rewrite squin programs.
//!
//! `rules` holds the local rules as Kirin `#[rewrite_rule]` patterns.
//! `inline` replaces each call by a copy of the graph of its callee.
//! `passes` runs those rules with Kirin's `RewriteDriver`, and it runs the
//! phase folding of whole graphs.

pub mod inline;
pub mod passes;
pub mod rules;

use kirin::prelude::*;

use crate::ir::Squin;

/// Insert `definition` next to `anchor` and return the new statement.
///
/// Every squin body is a graph, so the new statement becomes a node of the
/// graph that holds `anchor`. The node order of a graph carries no meaning.
/// A statement outside a graph gets the new statement right before it.
pub(crate) fn insert_near(
    rewriter: &mut Rewriter<'_, Squin>,
    anchor: Statement,
    definition: Squin,
) -> Result<Statement, RewriteError> {
    match *anchor.parent(rewriter.stage()) {
        Some(StatementParent::DiGraph(graph)) => {
            rewriter.create(InsertionPoint::DiGraph(graph), definition)
        }
        _ => rewriter.create(InsertionPoint::Before(anchor), definition),
    }
}
