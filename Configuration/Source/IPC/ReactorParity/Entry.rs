//! # LibraryMountain::IPC::ReactorParity::Entry: one merged catalog endpoint
//!
//! ## Contract
//!
//! - `endpoint`, `owner`, `sources`, `contract` and `candidates` are the merged
//!   facts for one canonical endpoint identity.
//! - `sources` is the union of every table that named the endpoint; `owner` is
//!   the first non-empty owner in build order; `contract` is the descriptor
//!   contract when a descriptor contributed, otherwise the conservative
//!   unclassified contract; `candidates` is the deduplicated priority list with
//!   descriptor candidates first.
//! - `is_gap` is structural: an entry with no candidate or only
//!   `Route::Unavailable` candidates declares no usable route.
//!
//! ## Limits
//!
//! - The entry is a plain value projected from `ReactorSchema::Canonical`
//!   descriptors and their compiled provenance; `Catalog` owns ordering and
//!   lookup.

/// One merged endpoint row of the parity catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
	/// Canonical `Reactor::Routing::Endpoint::name` method, wire or event
	/// name.
	pub endpoint: &'static str,

	/// Owning domain, namespace or generated source label.
	pub owner: &'static str,

	/// Fact tables that contributed this endpoint.
	pub sources: super::Source::Source,

	/// Observable contract; descriptor contracts win over conservative ones.
	pub contract: Reactor::Routing::Contract::Contract,

	/// Candidate routes in priority order, deduplicated by
	/// `(route, implementation, capability)`.
	pub candidates: Vec<Candidate>,
}

impl Entry {
	/// Whether the entry declares no usable route.
	pub fn is_gap(&self) -> bool {
		self.candidates.iter().all(|Candidate| Candidate.route.is_unavailable())
	}
}

use Reactor::Routing::Candidate::Candidate;
