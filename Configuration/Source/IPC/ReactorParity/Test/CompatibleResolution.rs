//! # LibraryMountain::IPC::ReactorParity::Test::CompatibleResolution: every catalog endpoint resolves deterministically under Compatible

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	let Available = Catalog::available();

	let Compatible = Policy::Compatible();

	let Report = Catalog.plan().report(&Available, &Compatible);

	let Expected_Gaps = Support::Expected_Gaps(Catalog);

	let Descriptor_Count = Support::Descriptor_Count();

	assert_eq!(Report.total, Catalog.entries().len());

	assert_eq!(
		Report.gap_endpoints, Expected_Gaps,
		"gap set must be exactly generated GAPS plus unusable-only endpoints"
	);

	assert_eq!(Report.gaps, Expected_Gaps.len());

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

	Support::Assert_Sorted(&Report.gap_endpoints);

	let Non_Gap = Report.total - Report.gaps;

	assert_eq!(Report.exact, Descriptor_Count);

	assert_eq!(Report.unverified, Non_Gap - Descriptor_Count);

	assert_eq!(Report.parity(), Descriptor_Count);

	for Entry in Catalog.entries() {
		let First =
			Catalog.plan().resolve(Entry.endpoint, &Available, &Compatible);

		assert_eq!(
			First,
			Catalog.plan().resolve(Entry.endpoint, &Available, &Compatible),
			"resolution for {} is not deterministic",
			Entry.endpoint
		);

		assert_eq!(
			First,
			Catalog.resolve(Entry.endpoint, &Compatible),
			"Catalog::resolve must match Plan::resolve for {}",
			Entry.endpoint
		);

		assert_eq!(
			First.is_gap(),
			Expected_Gaps.binary_search(&Entry.endpoint).is_ok(),
			"gap classification mismatch for {}",
			Entry.endpoint
		);

		if First.is_gap() {
			assert!(
				Entry.is_gap(),
				"only structurally gap entries may gap under Compatible: {}",
				Entry.endpoint
			);

			assert_eq!(First.route, None);

			assert_eq!(First.fidelity, Fidelity::Incompatible);

			assert!(!First.is_parity());
		} else {
			assert!(!Entry.is_gap());

			let Chosen = Entry
				.candidates
				.iter()
				.find(|Candidate| {
					Some(Candidate.route) == First.route
						&& Some(Candidate.implementation)
							== First.implementation
						&& Candidate.fidelity == First.fidelity
				})
				.unwrap_or_else(|| {
					panic!(
						"decision for {} names no declared candidate",
						Entry.endpoint
					)
				});

			if Entry.sources.contains(Source::Descriptor) {
				assert_eq!(First.route, Some(Route::Native));

				assert_eq!(
					First.implementation,
					Some("reactor-commands:native")
				);

				assert_eq!(First.fidelity, Fidelity::Exact);

				assert!(First.is_parity());

				assert!(Available.contains(Chosen.capability.unwrap_or_else(
					|| {
						panic!(
							"descriptor native without capability on {}",
							Entry.endpoint
						)
					}
				)));
			} else {
				assert_eq!(
					First.fidelity,
					Fidelity::Unverified,
					"generated endpoint {} must stay Unverified",
					Entry.endpoint
				);

				assert!(!First.is_parity());

				let Route = First.route.expect("non-gap route");

				assert!(!Route.is_unavailable());

				assert!(!Route.is_discard());
			}
		}
	}

	// Removing each descriptor capability in turn falls back to legacy under
	// Compatible and gaps under strict Parity.
	#[cfg(feature = "ReactorCommands")]
	for Descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
		let mut Partial = Available.clone();

		assert!(
			Partial.remove(Descriptor.capability),
			"descriptor capability {} is not available by default",
			Descriptor.capability
		);

		let Fallback =
			Catalog.plan().resolve(Descriptor.wire, &Partial, &Compatible);

		assert_eq!(
			Fallback.route,
			Some(Route::Legacy),
			"fallback route for {}",
			Descriptor.wire
		);

		assert_eq!(Fallback.implementation, Some("legacy:ipc"));

		assert_eq!(Fallback.fidelity, Fidelity::Unverified);

		assert!(!Fallback.is_parity());

		let Strict = Catalog.plan().resolve(
			Descriptor.wire,
			&Partial,
			&Policy::Parity(),
		);

		assert!(
			Strict.is_gap(),
			"strict parity must gap without capability for {}",
			Descriptor.wire
		);

		assert_eq!(Strict.reason, "NoAvailableCompatibleImplementation");
	}

	// With no capabilities at all, Compatible still serves every non-gap
	// endpoint through its declared fallback.
	let Empty = Reactor::Capability::CapabilitySet::CapabilitySet::new();

	let Empty_Report = Catalog.plan().report(&Empty, &Compatible);

	assert_eq!(Empty_Report.total, Report.total);

	assert_eq!(Empty_Report.gap_endpoints, Expected_Gaps);

	assert_eq!(Empty_Report.gaps, Expected_Gaps.len());

	assert_eq!(Empty_Report.exact, 0);

	assert_eq!(Empty_Report.unverified, Non_Gap);

	assert_eq!(Empty_Report.parity(), 0);
}

use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Policy::Policy;
use Reactor::Routing::Route::Route;

use super::{
	super::{Catalog::Catalog, Source::Source},
	Support,
};
