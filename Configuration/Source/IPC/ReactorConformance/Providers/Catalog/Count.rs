//! # LibraryMountain::IPC::ReactorConformance::Providers::Catalog::Count: provider catalog count checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"catalog-counts"` check:
//!   `Catalog::Current()` and its `Summary` are process-stable singletons; pins
//!   38 provider kinds, 73 registration wires and
//!   `descriptors().len() == Summary.provider_kinds`.
//! - With `Surface_Generated` and `ReactorSchema` compiled, also pins 36
//!   non-`ProviderType` protocols, 33 protocols with a provider callback, 49
//!   registration APIs (49 mapped: 33 kind-mapped, 16 protocol-mapped, 0
//!   unmapped, 49 with a generated surface), 36 kinds with an invocation and
//!   with a feature surface, 33 kinds in schema, 42 generated invocations, 35
//!   generated registrations and 7 structural gaps.
//!
//! ## Limits
//!
//! - These are fact-derived declared counts, not runtime behaviour; the
//!   extended counts require both generated surface tables and embedded Rest
//!   schema facts.

/// Builds the `catalog-counts` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("catalog-counts", Endpoint, Family, || {
		let Catalog = Catalog::Current();

		assert!(std::ptr::eq(Catalog, Catalog::Current()));

		let Summary = Catalog.summary();

		assert!(std::ptr::eq(Summary, Catalog.summary()));

		// Track-table facts plus the manifest-validated relay kind
		// hold in every feature combination.
		assert_eq!(Summary.provider_kinds, 38);

		assert_eq!(Summary.registration_wires, 73);

		assert_eq!(
			Catalog.descriptors().len(),
			Summary.provider_kinds
		);

		// Full fact-derived coverage requires both generated
		// surface tables and the embedded Rest schema facts.
		#[cfg(all(
			feature = "Surface_Generated",
			feature = "ReactorSchema"
		))]
		{
			assert_eq!(Summary.protocols, 36);

			assert_eq!(
				Summary.protocols_with_provider_callback,
				33
			);

			assert_eq!(Summary.registration_apis, 49);

			assert_eq!(Summary.apis_mapped, 49);

			assert_eq!(Summary.apis_kind_mapped, 33);

			assert_eq!(Summary.apis_protocol_mapped, 16);

			assert_eq!(Summary.apis_unmapped, 0);

			assert_eq!(Summary.apis_with_generated_surface, 49);

			assert_eq!(Summary.kinds_with_invocation, 36);

			assert_eq!(Summary.kinds_with_feature_surface, 36);

			assert_eq!(Summary.kinds_in_schema, 33);

			assert_eq!(Summary.generated_invocations, 42);

			assert_eq!(Summary.generated_registrations, 35);

			assert_eq!(Summary.gap_count(), 7);
		}
	})
}

use Reactor::Conformance::Check as Conformance_Check;

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
