//! # LibraryMountain::IPC::ReactorParity::Summary: runtime parity report
//!
//! ## Contract
//!
//! - `total` is the number of merged catalog endpoints.
//! - `sources` holds one `SourceCount` per individual `Source::Flags` entry, in
//!   flag declaration order; `count` returns the same number by flag.
//! - `parity` and `compatible` are the `PlanReport`s of `Catalog::plan()` under
//!   `Policy::Parity()` and `Policy::Compatible()` with `Catalog::available()`.
//! - `gaps` lists the sorted endpoint names of entries that declare no usable
//!   candidate (`Entry::is_gap`).
//!
//! ## Limits
//!
//! - Source counts are provenance membership counts, not disjoint buckets: an
//!   endpoint contributed by two tables counts once under each flag.
//! - The summary is a snapshot of declared routes and availability, not of
//!   runtime observations.

/// Count of catalog endpoints contributed by one fact table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCount {
	/// Provenance flag counted.
	pub flag: Source,

	/// Stable label of the flag (`Source::Flags`).
	pub source: &'static str,

	/// Endpoints whose provenance contains `flag`.
	pub count: usize,
}

/// Runtime parity summary of the whole catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
	/// Endpoints in the catalog.
	pub total: usize,

	/// Endpoint counts per individual source flag, in `Source::Flags` order.
	pub sources: Vec<SourceCount>,

	/// Resolution report under strict `Policy::Parity()`.
	pub parity: PlanReport,

	/// Resolution report under `Policy::Compatible()`.
	pub compatible: PlanReport,

	/// Sorted names of endpoints that declare no usable candidate.
	pub gaps: Vec<&'static str>,
}

impl Summary {
	/// Build the summary of `Catalog` against `Catalog::available()`.
	pub fn Build(Catalog: &Catalog) -> Self {
		let Entries = Catalog.entries();

		let Available = Catalog::available();

		let Sources = Source::Flags
			.iter()
			.map(|(Label, Flag)| {
				SourceCount {
					flag: *Flag,
					source: Label,
					count: Entries
						.iter()
						.filter(|Entry| Entry.sources.contains(*Flag))
						.count(),
				}
			})
			.collect();

		let Gaps = Entries
			.iter()
			.filter(|Entry| Entry.is_gap())
			.map(|Entry| Entry.endpoint)
			.collect();

		Self {
			total: Entries.len(),

			sources: Sources,

			parity: Catalog.plan().report(&Available, &Policy::Parity()),

			compatible: Catalog
				.plan()
				.report(&Available, &Policy::Compatible()),

			gaps: Gaps,
		}
	}

	/// Endpoints whose provenance contains `Flag`.
	pub fn count(&self, Flag: Source) -> usize {
		self.sources
			.iter()
			.find(|Each| Each.flag == Flag)
			.map_or(0, |Each| Each.count)
	}
}

use Reactor::Routing::PlanReport::PlanReport;
use Reactor::Routing::Policy::Policy;

use super::{Catalog::Catalog, Source::Source};
