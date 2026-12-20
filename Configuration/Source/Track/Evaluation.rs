//! # Mountain::Track::Evaluation: the three answers a predicate can give
//!
//! ## Contract
//!
//! - `Enum`: `True` accepts the method, `False` rejects it and `Unknown` means
//!   part of the predicate could not be read.
//! - `MUST` keep `Unknown` distinct from `False`.
//! - Refuses a boolean collapse: no variant turns `Unknown` into `False`
//!   (mechanism: three-variant `enum`).
//!
//! ## Limits
//!
//! - Carries no reason or source text for `Unknown`.
//!
//! Because: `Shim::Matches` asks a runtime gate, so its predicate accepts an
//! unknown set and a two-valued answer would manufacture a false finding.

/// The answer an evaluation can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// The predicate accepts the method.
	True,

	/// The predicate rejects the method.
	False,

	/// A part of the predicate could not be read, so neither answer is proven.
	Unknown,
}
