//! # LibraryMountain::IPC::ReactorConformance::Providers::Catalog: provider catalog conformance checks
//!
//! ## Contract
//!
//! - `Checks(Family)` builds the five `Providers::Catalog` checks in report
//!   order: `catalog-counts`, `catalog-structural-gaps`,
//!   `catalog-kind-mappings`, `catalog-plan-coverage` and
//!   `catalog-protocol-mappings`, all on endpoint `"Providers::Catalog"` and
//!   the supplied family.
//! - The checks derive the live provider catalog and pin the fact-derived
//!   counts (38 provider kinds, 73 registration wires, 36 non-`ProviderType`
//!   protocols, 49 registration APIs with 49 mapped and 0 unmapped, 7
//!   structural gaps), the kind/protocol API mappings and the routing plan
//!   coverage when `Surface_Generated` and `ReactorSchema` are compiled;
//!   without them only the base kind and wire counts are asserted.
//!
//! ## Limits
//!
//! - Counts and mappings are declared fact coverage, not runtime behaviour.
//! - Catalog count checks for protocol, API and gap coverage require both
//!   `Surface_Generated` and `ReactorSchema`; the base kind/wire counts hold
//!   without them.

pub mod Count;

pub mod KindMapping;

pub mod PlanCoverage;

pub mod ProtocolMapping;

pub mod StructuralGap;

/// Builds every provider-catalog check in report order.
pub fn Checks(Family: &str) -> Vec<Conformance_Check> {
	let Endpoint = "Providers::Catalog";

	vec![
		Count::Fn(Endpoint, Family),
		StructuralGap::Fn(Endpoint, Family),
		KindMapping::Fn(Endpoint, Family),
		PlanCoverage::Fn(Endpoint, Family),
		ProtocolMapping::Fn(Endpoint, Family),
	]
}

use Reactor::Conformance::Check::Check as Conformance_Check;