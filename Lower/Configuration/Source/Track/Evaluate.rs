//! # Track::Evaluate: one predicate against one method name
//!
//! ## Contract
//!
//! - `Fn(Form, Method) -> Evaluation::Enum`: evaluates one predicate against
//!   one method name.
//! - `MUST` answer `False` from `All` as soon as one part is `False`, even when
//!   another part is `Unknown`, and `True` from `Any` as soon as one part is
//!   `True` (mechanism: `match` arms inside the loop).
//! - `MUST` answer `Unknown` for `Unsupported` and for any form that touches an
//!   unreadable part without a decided answer (mechanism: `match`).
//! - A negation of `Unknown` is `Unknown` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not resolve a runtime condition; anything outside the predicate
//!   grammar is `Unknown`.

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
