//! # LibraryMountain::IPC::ReactorParity::Case: one generated catalog endpoint case
//!
//! ## Contract
//!
//! - `endpoint` is the exact method, wire or event name carried by one
//!   generated fact row: the canonical `Reactor::Routing::Endpoint::name`
//!   identity used by the routing catalog and the conformance report.
//! - `sources` is the single provenance flag of the table that emitted the row;
//!   merged catalog entries may carry several flags.
//!
//! ## Limits
//!
//! - A case is a raw row, not a merged entry: duplicate rows (the same Rest
//!   method claimed by two domains) yield two cases with the same endpoint.

/// One generated fact row turned into a catalog coverage case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
	/// Exact canonical endpoint name from the generated row.
	pub endpoint: &'static str,

	/// Provenance flag of the table that emitted the row.
	pub sources: Source,
}

impl Case {
	/// Build a case for one generated row.
	pub const fn new(endpoint: &'static str, sources: Source) -> Self {
		Self { endpoint, sources }
	}
}

use super::Source::Source;
