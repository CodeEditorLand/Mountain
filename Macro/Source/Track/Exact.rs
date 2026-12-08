//! # Track::Exact: the exact method names a predicate claims
//!
//! ## What this is
//!
//! The `Exact` leaves of a recursive predicate, in source order, without
//! repeats.
//!
//! ## Why it exists
//!
//! A domain that claims an exact name and has no handler arm is a reachable
//! failure: the dispatcher matches the method and then returns its
//! matched-without-handler error. Those names are the only claims that can be
//! enumerated, so they are the only ones a derivation may compare with the arm
//! list.
//!
//! ## What it refuses
//!
//! - An enumerated prefix: a prefix claims a set this function cannot name, so
//!   it contributes nothing here and the domain is marked partial instead.
//! - A duplicated name: the first occurrence is kept, so the record reads like
//!   the source.

use super::Predicate;

/// The exact method names a form claims.
pub fn Fn(Form:&Predicate::Enum) -> Vec<String> {
	let mut Names:Vec<String> = Vec::new();

	Collect(Form, &mut Names);

	Names
}

/// Collect the exact leaves of one form.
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
