//! # LibraryMountain::IPC::ReactorParity::Test::IntegrationWithSchemaAndConformance: one schema, one certificate truth

use Reactor::Routing::{Fidelity, Policy};

use super::super::{Catalog::Catalog, Source::Source};

#[test]
fn Fn() {

	let Catalog = Catalog::Current();

	// Structural checks never promote a generated endpoint to Exact parity.
	#[cfg(feature = "ReactorConformance")]
	{
		let Report = crate::IPC::ReactorConformance::Report::Current();

		for Entry in Catalog.entries() {
			if Entry.sources.contains(Source::Descriptor) {
				assert_eq!(
					Report.fidelity_for(Entry.endpoint),

					Fidelity::Exact,

					"descriptor endpoint {} must be behaviourally certified",

					Entry.endpoint
				);

				assert!(
					Catalog
						.resolve(Entry.endpoint, &Policy::Parity())
						.is_parity()
				);
			} else {
				assert_eq!(
					Report.fidelity_for(Entry.endpoint),

					Fidelity::Unverified,

					"generated endpoint {} has no behavioural certificate",

					Entry.endpoint
				);
			}
		}

		// Behavioural state-reactor suites legitimately earn Exact for
		// endpoints outside the routing catalog, so ExactEndpoints may be a
		// superset of the descriptor-backed catalog endpoints. Every
		// descriptor endpoint must still be certified, and the per-entry loop
		// above keeps every non-descriptor catalog endpoint Unverified.
		let Exact = crate::IPC::ReactorConformance::Report::ExactEndpoints::Fn();

		let Exact_Set:BBTreeSet<&str> =
			Exact.iter().map(String::as_str).collect();

		let mut Expected:Vec<String> = Catalog
			.entries()
			.iter()
			.filter(|Entry| Entry.sources.contains(Source::Descriptor))
			.map(|Entry| Entry.endpoint.to_string())
			.collect();

		Expected.sort();

		for Endpoint in &Expected {
			assert!(
				Exact_Set.contains(Endpoint.as_str()),

				"descriptor endpoint {Endpoint} must be behaviourally certified"
			);
		}
	}

	// Every routed catalog endpoint is described by the canonical schema plane,
	// and descriptor endpoints carry their capability/fallback metadata there.
	#[cfg(feature = "ReactorSchema")]
	{
		use Reactor::Schema::Mechanism;

		let Schema = crate::IPC::ReactorSchema::Canonical::Canonical::Current();

		for Entry in Catalog.entries() {
			let Descriptor = Schema.find(Entry.endpoint).unwrap_or_else(|| {
				panic!(
					"canonical schema is missing catalog endpoint {}",

					Entry.endpoint
				)
			});

			if Entry.sources.contains(Source::Descriptor) {
				assert_eq!(Descriptor.mechanism, Mechanism::Descriptor);

				assert!(
					Descriptor.capability.is_some(),

					"{} needs capability metadata",

					Entry.endpoint
				);

				assert!(
					Descriptor.fallback.is_some(),

					"{} needs fallback metadata",

					Entry.endpoint
				);
			}
		}
	}
}

use bbtree::unsync::BBTreeSet;
