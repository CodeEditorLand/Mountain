//! # Track::Predicate::Enumeration: can every accepted name be listed

/// Whether the accepted set can be enumerated from this form alone.
pub fn Fn(Form:&Predicate) -> bool {

	match Form {
		Predicate::Exact(_) => true,

		Predicate::All(Each) | Predicate::Any(Each) => Each.iter().all(Fn),

		Predicate::Prefix(_) | Predicate::Suffix(_) => false,

		Predicate::Not(_) => false,

		Predicate::Unsupported(_) => false,
	}
}

use super::Enum::TrackPredicateType as Predicate;
