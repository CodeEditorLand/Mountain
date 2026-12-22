//! # Track::Matches: the predicate one domain states
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Predicate::Enum, String>`: the tail expression of
//!   the domain's `Matches`, read with `Forms::Fn`.
//! - `MUST` treat a body that is not a single expression as `Unsupported`,
//!   never take the tail of a longer body (mechanism: `match` on
//!   `stmts.as_slice()`).
//! - Refuses a module with no `Matches` function by returning `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not model a statement before the tail expression; the predicate
//!   becomes `Unsupported` instead.
//! - An empty body is `Unsupported("no tail expression")`, not an error.

use super::{Forms, Predicate};

/// The recursive form one `Matches` body states.
pub fn Fn(Source:&syn::File) -> Result<Predicate::Enum, String> {

	let Function =
		M!(Take_Some_Or(super::Function::Fn(Source, "Matches"), Each, {
			return Err("no `Matches` function".to_string());
		}));

	match Function.block.stmts.as_slice() {
		// The body must be one expression. A statement before it is an effect
		// this reader does not model, so the claim becomes unreadable rather
		// than being taken from the tail alone.
		[syn::Stmt::Expr(Value, None)] => Ok(Forms::Fn(Value)),

		[] => {
			Ok(Predicate::Enum::Unsupported("no tail expression".to_string()))
		},

		_ => {
			Ok(Predicate::Enum::Unsupported(
				"more than one statement".to_string(),
			))
		},
	}
}
