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

	match Function.block.stmts.last() {
		Some(syn::Stmt::Expr(Value, None)) => Ok(Forms::Fn(Value)),

		_ => Ok(Predicate::Enum::Unsupported("no tail expression".to_string())),
	}
}
