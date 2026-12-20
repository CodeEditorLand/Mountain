//! # Track::Extraction: was the whole predicate understood
//!
//! ## Contract
//!
//! - `Fn(Form) -> bool`: whether every part of the predicate was read.
//! - `MUST` answer `false` for `Unsupported` and for any `All`/`Any` with an
//!   unreadable part (mechanism: `match`).
//! - A negation is as readable as its operand (mechanism: `Fn(One)`).
//!
//! ## Limits
//!
//! - Says nothing about whether the accepted set can be listed; `Enumeration`
//!   owns that.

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
