//! # LibraryMountain::IPC::ReactorParity::Test::IntegrationWithSchemaAndConformance: one schema, one certificate truth

use Reactor::Routing::{Fidelity, Policy};

use super::super::{Catalog::Catalog, Source::Source};

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	// Structural checks never promote a generated surface to Exact parity.
	#[cfg(feature = "ReactorConformance")]
	{
		let Report = crate::IPC::ReactorConformance::Report::Current();

		for Entry in Catalog.entries() {
			if Entry.sources.contains(Source::Descriptor) {
				assert_eq!(
					Report.fidelity_for(Entry.surface),
					Fidelity::Exact,
					"descriptor surface {} must be behaviourally certified",
					Entry.surface
				);

				assert!(
					Catalog
						.resolve(Entry.surface, &Policy::Parity())
						.is_parity()
				);
			} else {
				assert_eq!(
					Report.fidelity_for(Entry.surface),
					Fidelity::Unverified,
					"generated surface {} has no behavioural certificate",
					Entry.surface
				);
			}
		}

		let Exact = crate::IPC::ReactorConformance::Report::ExactSurfaces::Fn();

		let mut Expected:Vec<String> = Catalog
			.entries()
			.iter()
			.filter(|Entry| Entry.sources.contains(Source::Descriptor))
			.map(|Entry| Entry.surface.to_string())
			.collect();

		Expected.sort();

		assert_eq!(Exact, Expected);
	}

	// Every routed catalog surface is described by the canonical schema plane,
	// and descriptor surfaces carry their capability/fallback metadata there.
	#[cfg(feature = "ReactorSchema")]
	{
		use Reactor::Schema::Mechanism;

		let Schema = crate::IPC::ReactorSchema::Canonical::Canonical::Current();

		for Entry in Catalog.entries() {
			let Descriptor = Schema.find(Entry.surface).unwrap_or_else(|| {
				panic!(
					"canonical schema is missing catalog surface {}",
					Entry.surface
				)
			});

			if Entry.sources.contains(Source::Descriptor) {
				assert_eq!(Descriptor.mechanism, Mechanism::Descriptor);

				assert!(
					Descriptor.capability.is_some(),
					"{} needs capability metadata",
					Entry.surface
				);

				assert!(
					Descriptor.fallback.is_some(),
					"{} needs fallback metadata",
					Entry.surface
				);
			}
		}
	}
}
