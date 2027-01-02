//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::Summary: provider catalog counts and gaps
//!
//! ## Contract
//!
//! - `Build(Catalog)` counts the catalog's provider kinds, registration wires,
//!   derived non-`ProviderType` protocols, registration APIs (kind-mapped,
//!   protocol-mapped and unmapped), kinds with an invocation surface, kinds
//!   with a feature surface, kinds with a canonical schema descriptor,
//!   generated invocation/registration methods and every structural gap.
//! - `apis_mapped` is the sum of `apis_kind_mapped` and `apis_protocol_mapped`;
//!   `apis_unmapped` counts rows matched by neither.
//! - `gaps` is the sorted union of every kind descriptor gap and every API
//!   descriptor gap.
//! - `capability_coverage` is the `Reactor::Capability::Coverage` of the
//!   catalog's capability plan; `compatible` and `parity` are the
//!   `Reactor::Routing::PlanReport`s of the descriptor plan under
//!   `Policy::Compatible()` and `Policy::Parity()`.
//!
//! ## Limits
//!
//! - Counts are declared fact coverage, not runtime behaviour; generated routes
//!   remain `Fidelity::Unverified` and therefore never count as strict parity.

/// Counts and gaps derived from one provider catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
	/// Provider kind descriptors derived from the Track registration tables
	/// plus manifest-validated relay-only kinds.
	pub provider_kinds: usize,

	/// Registration wires across both Track tables plus relay-derived wires.
	pub registration_wires: usize,

	/// Derived non-`ProviderType` ExtHost protocol descriptors.
	pub protocols: usize,

	/// Protocol descriptors with at least one provider-style callback.
	pub protocols_with_provider_callback: usize,

	/// `register*Provider` registration API rows from Rest facts.
	pub registration_apis: usize,

	/// API rows matched to a provider kind or a protocol descriptor.
	pub apis_mapped: usize,

	/// API rows matched to a `ProviderType::DTOProviderType` provider kind.
	pub apis_kind_mapped: usize,

	/// API rows matched to a non-`ProviderType` protocol descriptor.
	pub apis_protocol_mapped: usize,

	/// API rows with no derivable provider kind or protocol.
	pub apis_unmapped: usize,

	/// API rows with an exact generated `VSCodeAPI` surface row.
	pub apis_with_generated_surface: usize,

	/// Provider kinds with at least one derived invocation method.
	pub kinds_with_invocation: usize,

	/// Provider kinds with a generated `ILanguageFeaturesService` surface.
	pub kinds_with_feature_surface: usize,

	/// Provider kinds whose feature surface resolves in the canonical schema.
	pub kinds_in_schema: usize,

	/// generated `ExtHostLanguageFeaturesShape` `$provide*`/`$prepare*`
	/// methods.
	pub generated_invocations: usize,

	/// generated `MainThreadLanguageFeaturesShape` `$register*` methods.
	pub generated_registrations: usize,

	/// Sorted structural gaps from all descriptors.
	pub gaps: Vec<Gap>,

	/// `Reactor::Capability` coverage of the kind requirements.
	pub capability_coverage: Coverage,

	/// Descriptor plan report under `Policy::Compatible()`.
	pub compatible: PlanReport,

	/// Descriptor plan report under `Policy::Parity()`.
	pub parity: PlanReport,
}

impl Summary {
	/// Build the summary of `Catalog`.
	pub fn Build(catalog: &Catalog) -> Self {
		let descriptors = catalog.descriptors();

		let apis = catalog.apis();

		let mut gaps: Vec<Gap> = descriptors
			.iter()
			.flat_map(|descriptor| descriptor.gaps.iter().cloned())
			.collect();

		for api in apis {
			gaps.extend(api.gaps.iter().cloned());
		}

		gaps.sort();

		let compatible =
			catalog.plan().report(catalog.available(), &Policy::Compatible());

		let parity =
			catalog.plan().report(catalog.available(), &Policy::Parity());

		Self {
			provider_kinds: descriptors.len(),

			registration_wires: descriptors
				.iter()
				.map(|descriptor| descriptor.registration_wires.len())
				.sum(),

			protocols: catalog.protocols().len(),

			protocols_with_provider_callback: catalog
				.protocols()
				.iter()
				.filter(|protocol| protocol.has_provider_callback())
				.count(),

			registration_apis: apis.len(),

			apis_mapped: apis
				.iter()
				.filter(|api| {
					api.provider_kind.is_some() || api.protocol.is_some()
				})
				.count(),

			apis_kind_mapped: apis
				.iter()
				.filter(|api| api.provider_kind.is_some())
				.count(),

			apis_protocol_mapped: apis
				.iter()
				.filter(|api| {
					api.provider_kind.is_none() && api.protocol.is_some()
				})
				.count(),

			apis_unmapped: apis
				.iter()
				.filter(|api| {
					api.provider_kind.is_none() && api.protocol.is_none()
				})
				.count(),

			apis_with_generated_surface: apis
				.iter()
				.filter(|api| api.generated_surface.is_some())
				.count(),

			kinds_with_invocation: descriptors
				.iter()
				.filter(|descriptor| descriptor.has_invocation())
				.count(),

			kinds_with_feature_surface: descriptors
				.iter()
				.filter(|descriptor| descriptor.feature_surface.is_some())
				.count(),

			kinds_in_schema: descriptors
				.iter()
				.filter(|descriptor| descriptor.schema_present)
				.count(),

			generated_invocations: catalog.generated_invocations().len(),

			generated_registrations: catalog.generated_registrations().len(),

			gaps,

			capability_coverage: catalog.capability_plan().coverage(),

			compatible,

			parity,
		}
	}

	/// Total number of structural gaps.
	pub fn gap_count(&self) -> usize { self.gaps.len() }

	/// Whether `gap` is present in the summary.
	pub fn has_gap(&self, gap: &Gap) -> bool {
		self.gaps.binary_search(gap).is_ok()
	}
}

use Reactor::Capability::Coverage::Coverage;
use Reactor::Routing::PlanReport::PlanReport;
use Reactor::Routing::Policy::Policy;

use super::{Catalog::Catalog, Gap::Gap};
