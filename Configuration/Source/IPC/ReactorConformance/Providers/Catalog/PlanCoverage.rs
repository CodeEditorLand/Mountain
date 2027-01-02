//! # LibraryMountain::IPC::ReactorConformance::Providers::Catalog::PlanCoverage: provider catalog routing plan coverage checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"catalog-plan-coverage"` check:
//!   always pins 38 descriptors.
//! - With `Surface_Generated` and `ReactorSchema` compiled, pins the
//!   capability coverage (`total` 38, `available` 36, `missing` 2, `legacy` 2,
//!   `degraded` 0, `unavailable` 0, `fallback` 2), compatible plan coverage
//!   (`total` 38, `unverified` 36, `gaps` 2) and parity gaps 38; resolves
//!   `$provideHover` to `RoutingRoute::Native` (not a gap) under
//!   `Policy::Compatible()` and to a gap under `Policy::Parity()`; an unknown
//!   surface resolves to a gap with no route and a non-empty reason.
//!
//! ## Limits
//!
//! - Routing coverage is declared plan metadata; it never claims runtime
//!   provider behaviour.

/// Builds the `catalog-plan-coverage` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("catalog-plan-coverage", Endpoint, Family, || {
		let Catalog = Catalog::Current();

		assert_eq!(Catalog.descriptors().len(), 38);

		#[cfg(all(
			feature = "Surface_Generated",
			feature = "ReactorSchema"
		))]
		{
			let Summary = Catalog.summary();

			assert_eq!(Summary.capability_coverage.total.Value(), 38);

			assert_eq!(
				Summary.capability_coverage.available.Value(),
				36
			);

			assert_eq!(Summary.capability_coverage.missing.Value(), 2);

			assert_eq!(Summary.capability_coverage.legacy.Value(), 2);

			assert_eq!(Summary.capability_coverage.degraded.Value(), 0);

			assert_eq!(
				Summary.capability_coverage.unavailable.Value(),
				0
			);

			assert_eq!(Summary.capability_coverage.fallback.Value(), 2);

			assert_eq!(Summary.compatible.total, 38);

			assert_eq!(Summary.compatible.unverified, 36);

			assert_eq!(Summary.compatible.gaps, 2);

			assert_eq!(Summary.parity.gaps, 38);

			let Compatible = Catalog.resolve(
				"$provideHover",
				&Policy::Compatible(),
			);

			assert!(!Compatible.is_gap());

			assert_eq!(
				Compatible.route,
				Some(RoutingRoute::Native)
			);

			let Strict = Catalog
				.resolve("$provideHover", &Policy::Parity());

			assert!(
				Strict.is_gap(),
				"unverified provider routes must never claim strict \
				 parity"
			);

			let Missing = Catalog.resolve(
				"reactor-conformance-providers.not-a-surface",
				&Policy::Compatible(),
			);

			assert!(Missing.is_gap());

			assert_eq!(Missing.route, None);

			assert!(!Missing.reason.is_empty());
		}
	})
}

use Reactor::Conformance::Check as Conformance_Check;
use Reactor::Routing::{
	Policy,
	Route as RoutingRoute,
};

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
