//! # Track::Finding: one disagreement the derivation could prove
//!
//! ## What this is
//!
//! A kind, the domain it belongs to, the operation it names, and the sentence
//! that says what was observed.
//!
//! ## Why it exists
//!
//! A derivation that carries only the happy path cannot be qualified: the
//! interesting output of reading a dispatcher is where its lists disagree.
//! Findings are reported, never repaired, so activating a route stays a visible
//! decision rather than a build-time side effect.
//!
//! ## What it refuses
//!
//! - A verdict: the record states the discrepancy; whether it is a defect is a
//!   separate decision.
//! - An activation: an unclaimed handler is reported, never routed.

/// One observed disagreement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// `Unimplemented` or `Unclaimed`.
	pub Kind:String,

	/// The domain the finding belongs to.
	pub Domain:String,

	/// The operation it names.
	pub Subject:String,

	/// What was observed, in one sentence.
	pub Detail:String,
}
