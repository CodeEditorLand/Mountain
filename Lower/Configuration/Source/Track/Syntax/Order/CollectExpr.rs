//! # Track::Syntax::Order::CollectExpr: collect the steps inside one top-level expression.

/// Collects the steps inside one top-level expression.
pub(crate) fn Fn(
	Expression: &syn::Expr,

	Steps: &mut Vec<Step::ModelStepRow>,
) -> Result<(), Vec<String>> {
	match Expression {
		syn::Expr::If(Value) => {
			Collect(&Value.then_branch.stmts, Steps)?;

			match &Value.else_branch {
				Some((_, Else)) => Fn(Else, Steps)?,

				None => {},
			}
		},

		syn::Expr::Block(Value) => Collect(&Value.block.stmts, Steps)?,

		_ => {},
	}

	Ok(())
}

use crate::Track::Model::Step;
use super::Collect::Fn as Collect;
