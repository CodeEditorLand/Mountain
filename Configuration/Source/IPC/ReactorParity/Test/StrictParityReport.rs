//! # LibraryMountain::IPC::ReactorParity::Test::StrictParityReport: strict parity admits only descriptor native routes

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	let Available = Catalog::available();

	let Report = Catalog.plan().report(&Available, &Policy::Parity());

	let Compatible_Report =
		Catalog.plan().report(&Available, &Policy::Compatible());

	let Descriptor_Count = Support::Descriptor_Count();

	assert_eq!(Report.total, Catalog.entries().len());

	assert_eq!(
		Report.exact
			+ Report.equivalent
			+ Report.degraded
			+ Report.unverified
			+ Report.gaps,
		Report.total
	);

	assert_eq!(Report.equivalent, 0);

	assert_eq!(Report.degraded, 0);

	assert_eq!(Report.unverified, 0);

	assert_eq!(Report.exact, Descriptor_Count);

	assert_eq!(Report.gaps, Report.total - Descriptor_Count);

	assert_eq!(Report.parity(), Descriptor_Count);

	assert!(
		!Report.is_complete(),
		"generated Unverified routes keep strict parity incomplete"
	);

	Support::Assert_Sorted(&Report.gap_endpoints);

	// Strict gaps are exactly the endpoints with no parity-grade candidate.
	let Expected: Vec<&'static str> = Catalog
		.entries()
		.iter()
		.filter(|Entry| !Entry.sources.contains(Source::Descriptor))
		.map(|Entry| Entry.endpoint)
		.collect();

	assert_eq!(Report.gap_endpoints, Expected);

	for Entry in Catalog.entries() {
		let Decision = Catalog.plan().resolve(
			Entry.endpoint,
			&Available,
			&Policy::Parity(),
		);

		assert_eq!(
			Decision,
			Catalog.plan().resolve(
				Entry.endpoint,
				&Available,
				&Policy::Parity()
			),
			"strict resolution for {} is not deterministic",
			Entry.endpoint
		);

		if Entry.sources.contains(Source::Descriptor) {
			assert_eq!(
				Decision.route,
				Some(Route::Native),
				"{}",
				Entry.endpoint
			);

			assert_eq!(
				Decision.implementation,
				Some("reactor-commands:native")
			);

			assert_eq!(Decision.fidelity, Fidelity::Exact);

			assert!(Decision.is_parity());
		} else {
			for Candidate in &Entry.candidates {
				assert_eq!(
					Candidate.fidelity,
					Fidelity::Unverified,
					"generated endpoint {} declares a non-Unverified candidate",
					Entry.endpoint
				);

				assert!(!Candidate.fidelity.counts_as_parity());
			}

			assert!(
				Decision.is_gap(),
				"strict parity must not accept generated endpoint {}",
				Entry.endpoint
			);

			assert!(!Decision.is_parity());

			assert_eq!(Decision.reason, "NoSemanticallyCompatibleRoute");

			assert!(
				Report.gap_endpoints.binary_search(&Entry.endpoint).is_ok()
			);
		}
	}

	#[cfg(feature = "ReactorCommands")]
	for Descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
		assert!(
			Available.contains(Descriptor.capability),
			"descriptor capability {} must be available",
			Descriptor.capability
		);

		let Decision = Catalog.plan().resolve(
			Descriptor.wire,
			&Available,
			&Policy::Parity(),
		);

		assert_eq!(Decision.route, Some(Route::Native));

		assert_eq!(Decision.implementation, Some("reactor-commands:native"));

		assert_eq!(Decision.fidelity, Fidelity::Exact);

		assert!(Decision.is_parity());
	}

	// Compatible keeps the explicit gap set while exposing generated routes as
	// Unverified rather than parity.
	let Expected_Gaps = Support::Expected_Gaps(Catalog);

	assert_eq!(Compatible_Report.total, Report.total);

	assert_eq!(Compatible_Report.gap_endpoints, Expected_Gaps);

	assert_eq!(Compatible_Report.exact, Descriptor_Count);

	assert_eq!(
		Compatible_Report.unverified,
		Compatible_Report.total - Compatible_Report.gaps - Descriptor_Count
	);

	assert_eq!(Compatible_Report.parity(), Descriptor_Count);

	assert_eq!(Compatible_Report.equivalent, 0);

	// No capabilities: strict parity admits nothing, while Compatible still
	// falls back for every non-gap endpoint.
	let Empty = Reactor::Capability::CapabilitySet::CapabilitySet::new();

	let Empty_Strict = Catalog.plan().report(&Empty, &Policy::Parity());

	assert_eq!(Empty_Strict.total, Report.total);

	assert_eq!(Empty_Strict.gaps, Empty_Strict.total);

	assert_eq!(Empty_Strict.gap_endpoints.len(), Empty_Strict.total);

	assert_eq!(Empty_Strict.exact, 0);

	assert_eq!(Empty_Strict.parity(), 0);

	let Every_Endpoint: Vec<&'static str> =
		Catalog.entries().iter().map(|Entry| Entry.endpoint).collect();

	assert_eq!(Empty_Strict.gap_endpoints, Every_Endpoint);

	let Empty_Compatible = Catalog.plan().report(&Empty, &Policy::Compatible());

	assert_eq!(Empty_Compatible.total, Report.total);

	assert_eq!(Empty_Compatible.gap_endpoints, Expected_Gaps);

	assert_eq!(Empty_Compatible.exact, 0);

	assert_eq!(Empty_Compatible.unverified, Report.total - Expected_Gaps.len());
}

use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Policy::Policy;
use Reactor::Routing::Route::Route;

use super::{
	super::{Catalog::Catalog, Source::Source},
	Support,
};
