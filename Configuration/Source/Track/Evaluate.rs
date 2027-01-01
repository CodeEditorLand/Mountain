//! # LibraryMountain::Track::Evaluate: one derived predicate against one method name
//!
//! ## Contract
//!
//! - `Fn(&Predicate::TrackPredicateEnum, &str) -> Evaluation::TrackEvaluation`:
//!   delegates to `Hosted::Predicate::Evaluate::Fn`.
//! - `MUST` answer `Unknown` for `Unsupported` for every method.
//!
//! ## Limits
//!
//! - Does not interpret `Unsupported`; it is never a prefix and never a
//!   rejection.

/// Evaluate one form against one method name.
pub fn Fn(
	Form: &Predicate::TrackPredicateEnum,

	Method: &str,
) -> Evaluation::TrackEvaluation {
	Hosted::Predicate::Evaluate::Fn(Form, Method)
}

use super::{Evaluation, Predicate};
