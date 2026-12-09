//! # Track::Record: one derived model
//!
//! ## What this is
//!
//! Every domain in dispatch order, the language provider registration table,
//! and the findings the derivation could prove.
//!
//! ## Why it exists
//!
//! The generator and the tests read the same record. Keeping it as a value
//! rather than as tokens means a test can assert a finding without parsing
//! generated source.
//!
//! ## What it refuses
//!
//! - A partial record: every domain the dispatcher names is present, or the
//!   derivation failed.

use super::{Domain, Finding, Provider};

/// One derived Track model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The domains, in dispatch order.
	pub Domain:Vec<Domain::Struct>,

	/// The registration table, in source order.
	pub Provider:Vec<Provider::Struct>,

	/// The disagreements the derivation could prove.
	pub Finding:Vec<Finding::Struct>,

	/// The realisations of `FileSystem.Stat`, one per wire path.
	pub Realization:Vec<crate::Protocol::Realization::Struct>,

	/// The delegation surface of the Cocoon service.
	pub Delegate:Vec<crate::Protocol::Delegate::Struct>,

	/// Every file the derivation read, relative to Mountain's root.
	///
	/// The build script turns this into `cargo:rerun-if-changed` directives. A
	/// derivation that reads a file it does not declare is a stale model
	/// waiting for a rebuild that never comes.
	pub Input:Vec<String>,
}
