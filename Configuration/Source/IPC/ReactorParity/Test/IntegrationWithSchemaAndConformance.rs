//! # LibraryMountain::IPC::ReactorParity::Test::IntegrationWithSchemaAndConformance: route catalog and schema truth

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	// Every routed catalog endpoint is described by the canonical schema plane,
	// and descriptor endpoints carry their capability/fallback metadata there.
	#[cfg(feature = "ReactorSchema")]
	{
		use Reactor::Schema::Mechanism::Mechanism;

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

use super::super::{Catalog::Catalog, Source::Source};
