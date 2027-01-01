//! # Protocol::Delegation::Realization: one implementation of one operation

//! ## Contract
//!
//! - `DelegationRealization`: one realisation of one operation - its name, the
//!   file that implements it, its link policy, the authority check observed in
//!   it, and the representation it answers with.
//! - `MUST NOT` be read as a boolean "same or not": the differences are named
//!   fields, because each one has a caller that depends on it.
//! - `Authority` MUST NOT be read as proof that a check dominates the metadata
//!   call; `CheckObserved` states only that a check appears in the source.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Protocol::Delegation::Stat`
//!   fills the fields and owns the classification.
//! - No constructor or validation: the closed sets on `Link`, `Authority` and
//!   `Representation` are documented, not enforced by the type.

/// One realisation of one operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelegationRealization {
	/// The realisation's name, e.g. `NativeIPC`.
	pub Name: String,

	/// The file that implements it, relative to Mountain's root.
	pub File: String,

	/// `InspectLink`, `FollowTarget`, `FollowAndIdentifyLink`, `Delegated` or
	/// `Unknown`.
	pub Link: String,

	/// `CheckObserved`, `NoLocalCheckObserved`, `Delegated` or `Unknown`.
	///
	/// `CheckObserved` means a check appears in the source; it does not mean
	/// the check dominates every path to the metadata call. Establishing that
	/// needs control-flow evidence, which this derivation does not produce.
	pub Authority: String,

	/// `IStat` or `CommonDTO`.
	pub Representation: String,
}
