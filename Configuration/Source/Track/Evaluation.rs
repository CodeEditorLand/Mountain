//! # Track::Evaluation: the three answers a predicate can give
//!
//! ## What this is
//!
//! Accepts, rejects, or cannot decide.
//!
//! ## Why it exists
//!
//! A two-valued answer forces every unreadable condition into "rejects", and
//! that is how a claim turns into a false finding: `Shim::Matches` asks a
//! runtime gate, so its predicate accepts an unknown set. `Unknown` is the only
//! honest answer, and it is the one that stops a reader from asserting that a
//! handler is unreachable.
//!
//! ## What it refuses
//!
//! - A boolean: `Unknown` cannot be spelled as `false`.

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
