//! # LibraryMountain::IPC::ReactorParity::Test::Support: shared generative assertions
//!
//! ## Contract
//!
//! - `Expected_Gaps` returns the sorted gap set required under
//!   `Policy::Compatible()` with `Catalog::available()`: every generated RPC
//!   gap row plus every catalog entry that declares no usable candidate.
//! - `Candidates_Unique` checks the `(route, implementation, capability)`
//!   deduplication key over a candidate list.
//! - `Descriptor_Count` returns the number of compiled descriptor rows (zero
//!   without `ReactorCommands`).
//! - `Assert_Sorted` checks a strictly ascending endpoint-name list.
//!
//! ## Limits
//!
//! - Helpers read the live generated tables; nothing is hardcoded per method.

use Reactor::Routing::Candidate::Candidate;

use super::super::Catalog::Catalog;

/// Sorted gap set expected under `Policy::Compatible()`.
pub fn Expected_Gaps(Catalog: &Catalog) -> Vec<&'static str> {
	let mut Gaps: BBTreeSet<&'static str> = BBTreeSet::new();

	#[cfg(feature = "Surface_Generated")]
	for Gap in crate::Generated::RPC::GAPS {
		Gaps.insert(Gap.Surface);
	}

	for Entry in Catalog.entries() {
		if Entry.is_gap() {
			Gaps.insert(Entry.endpoint);
		}
	}

	Gaps.into_iter().collect()
}

/// Whether every candidate has a unique `(route, implementation, capability)`.
pub fn Candidates_Unique(Candidates: &[Candidate]) -> bool {
	for (Index, Left) in Candidates.iter().enumerate() {
		for Right in &Candidates[Index + 1..] {
			if Left.route == Right.route
				&& Left.implementation == Right.implementation
				&& Left.capability == Right.capability
			{
				return false;
			}
		}
	}

	true
}

/// Number of compiled descriptor rows (zero without `ReactorCommands`).
pub fn Descriptor_Count() -> usize {
	#[cfg(feature = "ReactorCommands")]
	let Count = crate::IPC::CommandDescriptor::All::File::Fn().len();

	#[cfg(not(feature = "ReactorCommands"))]
	let Count = 0usize;

	Count
}

/// Assert `Endpoints` is strictly ascending.
pub fn Assert_Sorted(Endpoints: &[&'static str]) {
	for Pair in Endpoints.windows(2) {
		assert!(
			Pair[0] < Pair[1],
			"endpoints are not strictly sorted: {:?} >= {:?}",
			Pair[0],
			Pair[1]
		);
	}
}

use bbtree::unsync::BBTreeSet;