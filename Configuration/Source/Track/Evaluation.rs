//! # LibraryMountain::Track::Evaluation: the three answers a predicate can give
//!
//! ## Contract
//!
//! - `TrackEvaluation`: aliases
//!   `Hosted::Predicate::Evaluation::TrackEvaluation`: `True` accepts the
//!   method, `False` rejects it and `Unknown` means part of the predicate could
//!   not be read.
//! - `MUST` keep `Unknown` distinct from `False`.
//!
//! ## Limits
//!
//! - Carries no reason or source text for `Unknown`.

/// The answer an evaluation can give.
pub type TrackEvaluation =
	Hosted::Predicate::Evaluation::PredicateEvaluationEnum;
