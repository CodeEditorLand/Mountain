//! # Track::Model::Record: one derived model

//! ## Contract
//!
//! - `ModelRecordRow`: one derived Track model - domains in dispatch order, the
//!   provider registration table in source order, the findings the derivation
//!   could prove, the stat realisations, the Cocoon delegation surface, and
//!   every file the derivation read.
//! - `MUST` keep `Domain` in dispatch order and `Provider` in source order
//!   (mechanism: `Derive` iterates steps in order and `Table` preserves array
//!   order).
//! - `MUST` list in `Input` every file the derivation read, relative to
//!   Mountain's root, so the build script can watch each one (mechanism:
//!   `Derive` appends every read path; `Build/Model` watches `Input`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Derive` fills every field and
//!   returns `Err` rather than a partial record when the derivation fails.
//! - Does not enforce field order or completeness in the type; those are
//!   `Derive`'s obligations.

/// One derived Track model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRecordRow {
	/// The domains, in dispatch order.
	pub Domain: Vec<Domain::ModelDomain>,

	/// The registration table, in source order.
	pub Provider: Vec<Provider::ModelProvider>,

	/// The disagreements the derivation could prove.
	pub Finding: Vec<Finding::ModelFinding>,

	/// The realisations of `FileSystem.Stat`, one per realisation source.
	pub Realization:
		Vec<crate::Protocol::Delegation::Realization::DelegationRealization>,

	/// The delegation surface of the Cocoon service.
	pub Delegate:
		Vec<crate::Protocol::Delegation::Delegate::DelegationDelegate>,

	/// Every file the derivation read, relative to Mountain's root.
	///
	/// The build script turns this into `cargo:rerun-if-changed` directives. A
	/// derivation that reads a file it does not declare is a stale model
	/// waiting for a rebuild that never comes.
	pub Input: Vec<String>,
}

use super::{Domain, Finding, Provider};
