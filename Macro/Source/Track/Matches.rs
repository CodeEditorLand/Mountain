//! # Track::Matches: the predicate one domain states
//!
//! ## What this is
//!
//! The tail expression of a domain's `Matches`, read as a recursive predicate.
//!
//! ## Why it exists
//!
//! The claimed set is the predicate's meaning, and it is the only part of the
//! dispatcher that is stated as a condition rather than as a list. Reading it
//! as a condition is what lets `register_*_provider` be recorded as a
//! conjunction instead of being lost.
//!
//! ## What it refuses
//!
//! - A silent `true`: a body this reader cannot classify becomes `Unsupported`,
//!   which evaluates to `Unknown`.
//! - A panic: a missing function or a missing tail expression is an error.

use super::{Forms, Predicate};

/// The recursive form one `Matches` body states.
pub fn Fn(Source:&syn::File) -> Result<Predicate::Enum, String> {
	let Function = match super::Function::Fn(Source, "Matches") {
		Some(Each) => Each,

		None => {
			return Err("no `Matches` function".to_string());
		},
	};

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
