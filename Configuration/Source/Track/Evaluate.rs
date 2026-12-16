//! # Track::Evaluate: one derived predicate against one method name
//!
//! ## What this is
//!
//! Walks a recursive predicate and returns `True`, `False` or `Unknown`.
//!
//! ## Why it exists
//!
//! The derived model is evidence only if it can be asked a question. This is
//! the question: does this domain claim this method? A conjunction is `False`
//! as soon as one part is `False` even when another part is unreadable; a
//! disjunction is `True` as soon as one part is `True`; anything else that
//! touches an unreadable part is `Unknown`.
//!
//! ## What it refuses
//!
//! - A short-circuit that hides the unknown: `All` and `Any` answer
//!   `True`/`False` only when every part they depend on was read.
//! - An interpretation of `Unsupported`: it is `Unknown` for every method,
//!   never a prefix and never a rejection.

use super::{Evaluation, Predicate};

/// Evaluate one form against one method name.
pub fn Fn(Form:&Predicate::Enum, Method:&str) -> Evaluation::Enum {
	match Form {
		Predicate::Enum::Exact(Text) => {
			match Text == Method {
				true => Evaluation::Enum::True,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::Enum::Prefix(Text) => {
			match Method.starts_with(Text.as_str()) {
				true => Evaluation::Enum::True,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::Enum::Suffix(Text) => {
			match Method.ends_with(Text.as_str()) {
				true => Evaluation::Enum::True,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::Enum::All(Each) => {
			let mut Unknown = false;

			for One in Each {
				match Fn(One, Method) {
					Evaluation::Enum::False => {
						return Evaluation::Enum::False;
					},

					Evaluation::Enum::Unknown => {
						Unknown = true;
					},

					Evaluation::Enum::True => {},
				}
			}

			match Unknown {
				true => Evaluation::Enum::Unknown,

				false => Evaluation::Enum::True,
			}
		},

		Predicate::Enum::Any(Each) => {
			let mut Unknown = false;

			for One in Each {
				match Fn(One, Method) {
					Evaluation::Enum::True => {
						return Evaluation::Enum::True;
					},

					Evaluation::Enum::Unknown => {
						Unknown = true;
					},

					Evaluation::Enum::False => {},
				}
			}

			match Unknown {
				true => Evaluation::Enum::Unknown,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::Enum::Not(One) => {
			match Fn(One, Method) {
				Evaluation::Enum::True => Evaluation::Enum::False,

				Evaluation::Enum::False => Evaluation::Enum::True,

				Evaluation::Enum::Unknown => Evaluation::Enum::Unknown,
			}
		},

		Predicate::Enum::Unsupported(_) => Evaluation::Enum::Unknown,
	}
}
