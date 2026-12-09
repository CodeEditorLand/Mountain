//! # Track::Domain: one domain as the dispatcher runs it
//!
//! ## What this is
//!
//! A domain's name, its position, whether it may decline, the recursive
//! predicate its `Matches` states, the operations its handler implements, and
//! the two disagreements between those lists.
//!
//! ## Why it exists
//!
//! Four lists decide what a method name becomes: precedence, the predicate, the
//! handler arms, and the decline convention. Three are stated in different
//! files and the fourth is stated nowhere, so the behaviour is not readable
//! from any one of them. One record per domain is the readable form.
//!
//! ## What it refuses
//!
//! - A merged operation list: claimed and implemented stay separate, because
//!   their disagreement is the finding.
//! - A verdict from a partial predicate: `Partial` marks a claim whose accepted
//!   set cannot be enumerated, so an empty `Unclaimed` is not proof.

use super::Predicate;

/// One domain in the dispatcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The domain's module name.
	pub Name:String,

	/// Its position in the `Try!` sequence, from zero.
	pub Order:u32,

	/// Whether `None` from `CreateEffect` means "not mine".
	pub Declining:bool,

	/// The recursive form its `Matches` accepts.
	pub Predicate:Predicate::Enum,

	/// The operations its `CreateEffect` implements.
	pub Operation:Vec<String>,

	/// Whether every part of the predicate was read.
	pub Extraction:bool,

	/// Whether the accepted set can be listed from the predicate alone.
	pub Enumeration:bool,

	/// Claimed exactly, but with no handler arm.
	pub Unimplemented:Vec<String>,

	/// Implemented, but no predicate form accepts it.
	pub Unclaimed:Vec<String>,
}
