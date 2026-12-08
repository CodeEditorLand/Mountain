//! # Track::Complete: whether a claim can be enumerated
//!
//! ## What this is
//!
//! Whether every method a predicate accepts can be named from the predicate
//! alone.
//!
//! ## Why it exists
//!
//! An empty "unclaimed" list means one of two very different things: every
//! handler is reachable, or the predicate accepts a set nobody enumerated. A
//! prefix, a suffix, a negation or an unreadable condition makes the claim
//! partial, and a partial claim must not produce a defect report.
//!
//! ## What it refuses
//!
//! - An optimistic reading: a conjunction of exact names is complete; anything
//!   else is not, including a negation of exact names.

use super::Predicate;

/// Whether the accepted set can be enumerated from this form alone.
pub fn Fn(Form:&Predicate::Enum) -> bool {
	match Form {
		Predicate::Enum::Exact(_) => true,

		Predicate::Enum::Prefix(_) | Predicate::Enum::Suffix(_) => false,

		Predicate::Enum::All(Each) | Predicate::Enum::Any(Each) => {
			Each.iter().all(Fn)
		},

		Predicate::Enum::Not(_) => false,

		Predicate::Enum::Unsupported(_) => false,
	}
}
