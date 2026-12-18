//! # Protocol::Realization: one implementation of one operation
//!
//! ## What this is
//!
//! A name, the file that implements it, its symbolic-link policy, whether it
//! checks path authority, and the representation it answers with.
//!
//! ## Why it exists
//!
//! Two functions that both "stat a file" can differ in whether they follow a
//! link, whether they consult the access policy, and what they return. Those
//! three differences are the whole of the compatibility question, so they are
//! the record.
//!
//! ## What it refuses
//!
//! - A boolean "same or not": the differences are named, because they are
//!   deliberate and each one has a caller that depends on it.
//! - A path: the record names the file relative to Mountain's root.

/// One realisation of one operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The realisation's name, e.g. `NativeIPC`.
	pub Name:String,

	/// The file that implements it, relative to Mountain's root.
	pub File:String,

	/// `InspectLink`, `FollowTarget`, `FollowAndIdentifyLink`, `Delegated` or
	/// `Unknown`.
	pub Link:String,

	/// `CheckObserved`, `NoLocalCheckObserved`, `Delegated` or `Unknown`.
	///
	/// `CheckObserved` means a check appears in the source; it does not mean
	/// the check dominates every path to the metadata call. Establishing that
	/// needs control-flow evidence, which this derivation does not produce.
	pub Authority:String,

	/// `IStat`, `CommonDTO` or `StatResponse`.
	pub Representation:String,
}
