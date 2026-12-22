//! # Track::Enumeration: can every accepted name be listed
//!
//! ## Contract
//!
//! - `Fn(Form) -> bool`: whether the set of names the predicate accepts can be
//!   listed from the form alone - true for `Exact`, and for `All`/`Any` whose
//!   every part is enumerable.
//! - `MUST` answer `false` for `Prefix`, `Suffix`, `Not` and `Unsupported`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not decide membership for one name; `Evaluate` does.
//! - A prefix accepts an unbounded set and is not a defect; `false` here means
//!   "cannot be listed", never "rejects".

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
