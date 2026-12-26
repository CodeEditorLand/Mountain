//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::Summary: provider catalog counts and gaps
//!
//! ## Contract
//!
//! - `Build(Catalog)` counts the catalog's provider kinds, registration wires,
//!   registration APIs (mapped and unmapped), kinds with an invocation surface,
//!   kinds with a feature surface, kinds with a canonical schema descriptor,
//!   Water invocation/registration methods and every structural gap.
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

use Reactor::{
	Capability::Coverage,
	Routing::{PlanReport, Policy},
};

use super::{Catalog::Catalog, Gap::Gap};

/// Counts and gaps derived from one provider catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
	/// Provider kind descriptors derived from the Track registration tables.
	pub provider_kinds:usize,

	/// Registration wires across both Track tables.
	pub registration_wires:usize,

	/// `register*Provider` registration API rows from Rest facts.
	pub registration_apis:usize,

	/// API rows matched to a provider kind.
	pub apis_mapped:usize,

	/// API rows with no derivable provider kind.
	pub apis_unmapped:usize,

	/// Provider kinds with at least one derived invocation method.
	pub kinds_with_invocation:usize,

	/// Provider kinds with a generated `ILanguageFeaturesService` surface.
	pub kinds_with_feature_surface:usize,

	/// Provider kinds whose feature surface resolves in the canonical schema.
	pub kinds_in_schema:usize,

	/// Water `ExtHostLanguageFeaturesShape` `$provide*`/`$prepare*` methods.
	pub water_invocations:usize,

	/// Water `MainThreadLanguageFeaturesShape` `$register*` methods.
	pub water_registrations:usize,

	/// Sorted structural gaps from all descriptors.
	pub gaps:Vec<Gap>,

	/// `Reactor::Capability` coverage of the kind requirements.
	pub capability_coverage:Coverage,

	/// Descriptor plan report under `Policy::Compatible()`.
	pub compatible:PlanReport,

	/// Descriptor plan report under `Policy::Parity()`.
	pub parity:PlanReport,
}

impl Summary {
	/// Build the summary of `Catalog`.
	pub fn Build(catalog:&Catalog) -> Self {
		let descriptors = catalog.descriptors();

		let apis = catalog.apis();

		let mut gaps:Vec<Gap> = descriptors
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
			provider_kinds:descriptors.len(),

			registration_wires:descriptors
				.iter()
				.map(|descriptor| descriptor.registration_wires.len())
				.sum(),

			registration_apis:apis.len(),

			apis_mapped:apis
				.iter()
				.filter(|api| api.provider_kind.is_some())
				.count(),

			apis_unmapped:apis
				.iter()
				.filter(|api| api.provider_kind.is_none())
				.count(),

			kinds_with_invocation:descriptors
				.iter()
				.filter(|descriptor| descriptor.has_invocation())
				.count(),

			kinds_with_feature_surface:descriptors
				.iter()
				.filter(|descriptor| descriptor.feature_surface.is_some())
				.count(),

			kinds_in_schema:descriptors
				.iter()
				.filter(|descriptor| descriptor.schema_present)
				.count(),

			water_invocations:catalog.water_invocations().len(),

			water_registrations:catalog.water_registrations().len(),

			gaps,

			capability_coverage:catalog.capability_plan().coverage(),

			compatible,

			parity,
		}
	}

	/// Total number of structural gaps.
	pub fn gap_count(&self) -> usize { self.gaps.len() }

	/// Whether `gap` is present in the summary.
	pub fn has_gap(&self, gap:&Gap) -> bool {
		self.gaps.binary_search(gap).is_ok()
	}
}
