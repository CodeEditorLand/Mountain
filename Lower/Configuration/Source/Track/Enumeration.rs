//! # Track::Enumeration: can every accepted name be listed
//!
//! ## What this is
//!
//! Whether the set a predicate accepts is finite and nameable from the form
//! alone.
//!
//! ## Why it exists
//!
//! A prefix accepts an unbounded set, and that is not a defect: it is a claim
//! about a namespace. What it does mean is that an empty "unclaimed" list is
//! not proof that every handler is reachable. Membership for a particular name
//! is still decidable - that is `Evaluate` - so the two questions must be
//! answered separately.
//!
//! ## What it refuses
//!
//! - An optimistic reading: a conjunction of exact names is finite; anything
//!   touching a prefix, a suffix or a negation is not.
//! - An unreadable form counted as finite.

use super::Predicate;

/// Whether the accepted set can be enumerated from this form alone.
pub fn Fn(Form:&Predicate::Enum) -> bool {
	match Form {
		Predicate::Enum::Exact(_) => true,

		Predicate::Enum::All(Each) | Predicate::Enum::Any(Each) => {
			Each.iter().all(Fn)
		},

		Predicate::Enum::Prefix(_) | Predicate::Enum::Suffix(_) => false,

		Predicate::Enum::Not(_) => false,

		Predicate::Enum::Unsupported(_) => false,
	}
}
