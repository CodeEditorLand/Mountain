//! # Track::Model::Finding: one disagreement the derivation could prove

//! ## Contract
//!
//! - `ModelFinding`: one observed disagreement - its kind, domain, subject and
//!   the sentence that says what was observed.
//! - `MUST` report only: no field routes or repairs a handler (mechanism: a
//!   value type with no behaviour).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Derive` fills the fields.
//! - States the discrepancy; whether it is a defect is a separate decision.

/// One observed disagreement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFinding {
	/// The finding kind: `Unimplemented`, `Unclaimed`, `Shadowed`,
	/// `Unresolved` or `NoLocalCheckObserved`.
	pub Kind: String,

	/// The domain the finding belongs to: a Track domain, or `FileSystem.Stat`
	/// for a stat realisation.
	pub Domain: String,

	/// The subject it names: an operation, or the realisation name for
	/// `NoLocalCheckObserved`.
	pub Subject: String,

	/// What was observed, in one sentence.
	pub Detail: String,
}
