//! # Track::Exact: the method names a predicate provably accepts
//!
//! ## What this is
//!
//! The names a predicate accepts, taken from the string literals it mentions
//! and retained only when the whole predicate evaluates to `True` for them.
//!
//! ## Why it exists
//!
//! A literal appearing in a predicate is a *candidate*, not a member of its
//! denotation. `!MethodName.eq("excluded")` mentions `excluded` and rejects it;
//! a contradiction mentions names it cannot accept. Collecting literals
//! directly reports an excluded operation as claimed, and then reports a
//! handler for it as unimplemented - a finding manufactured by the reader.
//!
//! The algorithm is therefore two steps: collect finite candidates, evaluate
//! the complete predicate for each, keep the proven ones.
//!
//! ## What it refuses
//!
//! - A name under a negation: it is a candidate that fails the evaluation.
//! - An enumerated prefix: a prefix claims a set this function cannot name, so
//!   it contributes no candidate and the domain is marked partial instead.
//! - A duplicated name: the first occurrence is kept, so the record reads like
//!   the source.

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
