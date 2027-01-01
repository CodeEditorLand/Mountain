//! # Track::Syntax::Order::Collect: collect the steps of one statement list.

/// Collects the steps of one statement list, descending into `if` and block
/// bodies.
pub(crate) fn Fn(
	Statements: &[syn::Stmt],

	Steps: &mut Vec<Step::ModelStepRow>,
) -> Result<(), Vec<String>> {
	for Each in Statements {
		match Each {
			syn::Stmt::Macro(Value) => {
				let Declining = match () {
					_ if Value.mac.path.is_ident("Try") => false,

					_ if Value.mac.path.is_ident("TryDeclining") => true,

					_ => continue,
				};

				match Value.mac.parse_body::<syn::Ident>() {
					Ok(Ident) => {
						Steps.push(Step::ModelStepRow {
							Declining,

							Name: Ident.to_string(),
						});
					},

					Err(Each) => {
						return Err(vec![format!(
							"`{}` body: {Each}",
							if Declining { "TryDeclining!" } else { "Try!" }
						)]);
					},
				}
			},

			syn::Stmt::Expr(Expression, _) => CollectExpr(Expression, Steps)?,

			_ => {},
		}
	}

	Ok(())
}

use crate::Track::Model::Step;
use super::CollectExpr::Fn as CollectExpr;
