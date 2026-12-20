//! # Track::Exact: the method names a predicate provably accepts
//!
//! ## Contract
//!
//! - `Fn(Form) -> Vec<String>`: the string literals the form mentions, kept
//!   only when `Evaluate::Fn(Form, Name)` is `True`.
//! - `MUST NOT` report a name under a negation or in a rejecting branch
//!   (mechanism: the `Evaluate` filter).
//! - A `Prefix` or `Suffix` contributes no candidate (mechanism: `Collect`).
//! - A duplicated literal is kept once, at its first occurrence (mechanism:
//!   `Collect`).
//!
//! ## Limits
//!
//! - The list is the finite candidates that survived evaluation, not the
//!   predicate's denotation; a prefix's accepted set is never listed.

use super::{Evaluate, Evaluation, Predicate};

/// The method names a form provably accepts.
pub fn Fn(Form:&Predicate::Enum) -> Vec<String> {

	let mut Candidates:Vec<String> = Vec::new();

	Collect(Form, &mut Candidates);

	Candidates
		.into_iter()
		.filter(|Name| Evaluate::Fn(Form, Name) == Evaluation::Enum::True)
		.collect()
}

/// Collect the string literals one form mentions, wherever they sit.
///
/// Implementation detail: `Collect` is private and used by `Fn` alone.
fn Collect(Form:&Predicate::Enum, Names:&mut Vec<String>) {

	match Form {
		Predicate::Enum::Exact(Text) => {
			match Names.iter().any(|Each| Each == Text) {
				true => {},

				false => Names.push(Text.clone()),
			}
		},

		Predicate::Enum::All(Each) | Predicate::Enum::Any(Each) => {
			for One in Each {
				Collect(One, Names);
			}
		},

		Predicate::Enum::Not(One) => Collect(One, Names),

		Predicate::Enum::Prefix(_) | Predicate::Enum::Suffix(_) => {},

		Predicate::Enum::Unsupported(_) => {},
	}
}
