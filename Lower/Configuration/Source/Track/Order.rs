//! # Track::Order: the `Try!` sequence, in source order
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Vec<Step::Struct>, Vec<String>>`: every `Try!` and
//!   `TryDeclining!` invocation in the dispatcher's `Fn`, in source order, with
//!   its decline flag.
//! - `MUST` descend into top-level `if` and block bodies, so a step guarded by
//!   a claim lookup (for example the generated `EffectClaims::Domain` check for
//!   `SCM`) is still a step in dispatch order (mechanism: `Collect` and
//!   `CollectExpr`).
//! - Refuses a macro body that is not a single identifier, a dispatcher with no
//!   `Fn`, and a dispatcher with no step, by returning `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads the top-level statements of `Fn`, plus the bodies of top-level `if`
//!   and block expressions; a step nested in any other expression is not seen.
//! - Recognises a bare `Try!`/`TryDeclining!` path only; a qualified path is
//!   skipped.
//!
//! Implementation detail: `Collect` and `CollectExpr` are private and used by
//! `Fn` alone.

use super::Step;

/// The dispatcher's steps, in source order.
pub fn Fn(Source:&syn::File) -> Result<Vec<Step::Struct>, Vec<String>> {
	let Function = M!(Take_Some_Or(super::Function::Fn(Source, "Fn"), Each, {
		return Err(vec!["the dispatcher has no `Fn` function".to_string()]);
	}));

	let mut Steps:Vec<Step::Struct> = Vec::new();

	Collect(&Function.block.stmts, &mut Steps)?;

	match Steps.is_empty() {
		true => Err(vec!["the dispatcher has no `Try!` sequence".to_string()]),

		false => Ok(Steps),
	}
}

/// Collects the steps of one statement list, descending into `if` and block
/// bodies.
fn Collect(
	Statements:&[syn::Stmt],

	Steps:&mut Vec<Step::Struct>,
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
						Steps.push(Step::Struct {
							Declining,

							Name:Ident.to_string(),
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

/// Collects the steps inside one top-level expression.
fn CollectExpr(
	Expression:&syn::Expr,

	Steps:&mut Vec<Step::Struct>,
) -> Result<(), Vec<String>> {
	match Expression {
		syn::Expr::If(Value) => {
			Collect(&Value.then_branch.stmts, Steps)?;

			match &Value.else_branch {
				Some((_, Else)) => CollectExpr(Else, Steps)?,

				None => {},
			}
		},

		syn::Expr::Block(Value) => Collect(&Value.block.stmts, Steps)?,

		_ => {},
	}

	Ok(())
}
