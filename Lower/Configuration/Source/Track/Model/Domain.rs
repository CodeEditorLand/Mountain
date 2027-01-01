//! # Track::Model::Domain: one domain as the dispatcher runs it

//! ## Contract
//!
//! - `ModelDomain`: one domain - its name, position, decline convention,
//!   recursive predicate, implemented operations, extraction and enumeration
//!   flags, and the two disagreements between predicate and handler.
//! - `MUST` keep claimed and implemented separate (`Unimplemented` versus
//!   `Unclaimed`), because their disagreement is the finding (mechanism:
//!   separate fields).
//! - `Unclaimed` MUST be read together with `Extraction`: an empty list is not
//!   proof when `Extraction` is false (mechanism: `Derive` leaves it empty).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Derive` fills the fields.
//! - `Enumeration` false means the accepted set cannot be listed from the
//!   predicate, not that the predicate is unreadable.

/// One domain in the dispatcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelDomain {
	/// The domain's module name.
	pub Name: String,

	/// Its position in the `Try!` sequence, from zero.
	pub Order: u32,

	/// Whether `None` from `CreateEffect` means "not mine".
	pub Declining: bool,

	/// The recursive form its `Matches` accepts.
	pub Predicate: Predicate,

	/// The operations its `CreateEffect` implements.
	pub Operation: Vec<String>,

	/// Whether every part of the predicate was read.
	pub Extraction: bool,

	/// Whether the accepted set can be listed from the predicate alone.
	pub Enumeration: bool,

	/// Claimed exactly, but with no handler arm.
	pub Unimplemented: Vec<String>,

	/// Implemented, but no predicate form accepts it.
	pub Unclaimed: Vec<String>,
}

use crate::Track::Predicate::Enum::TrackPredicateType as Predicate;
