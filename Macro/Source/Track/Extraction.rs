//! # Track::Extraction: was the whole predicate understood
//!
//! ## What this is
//!
//! Whether every part of a predicate was read, independent of whether its
//! accepted set can be listed.
//!
//! ## Why it exists
//!
//! Two very different failures were one boolean. `Extraction` answers "did the
//! reader understand this condition"; `Enumeration` answers "can every accepted
//! name be listed". A prefix is understood and not enumerable; an unreadable
//! call is neither. Conflating them makes a reader either refuse a sound
//! predicate or trust an unsound one.
//!
//! ## What it refuses
//!
//! - An unreadable condition: it is not understood, whatever else is known.
//! - A guess: a negation of a understood form is understood; a negation of an
//!   unreadable one is not.

use super::Predicate;

/// Whether every part of the form was read.
pub fn Fn(Form:&Predicate::Enum) -> bool {
	match Form {
		Predicate::Enum::Exact(_) => true,

		Predicate::Enum::Prefix(_) | Predicate::Enum::Suffix(_) => true,

		Predicate::Enum::All(Each) | Predicate::Enum::Any(Each) => {
			Each.iter().all(Fn)
		},

		Predicate::Enum::Not(One) => Fn(One),

		Predicate::Enum::Unsupported(_) => false,
	}
}
