//! # Track::Predicate::Extraction: was the whole predicate understood

/// Whether every part of the form was read.
pub fn Fn(Form: &Predicate) -> bool {
	match Form {
		Predicate::Exact(_) => true,

		Predicate::Prefix(_) | Predicate::Suffix(_) => true,

		Predicate::All(Each) | Predicate::Any(Each) => Each.iter().all(Fn),

		Predicate::Not(One) => Fn(One),

		Predicate::Unsupported(_) => false,
	}
}

use super::Enum::TrackPredicateType as Predicate;
