//! # Track::Evaluation: the three answers a predicate can give
//!
//! ## Contract
//!
//! - `Enum`: the three answers an evaluation can give - `True`, `False` and
//!   `Unknown`.
//! - `MUST NOT` collapse `Unknown` into `False`: the type keeps them distinct
//!   (mechanism: separate enum variants).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Evaluate` produces the value and
//!   `Derive` compares it.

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
