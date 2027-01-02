//! # LibraryMountain::IPC::ReactorSchema::Canonical: build the canonical schema plane
//!
//! ## Contract
//!
//! - `Build()` MUST register every source in the root precedence order
//!   (`VSCodeDts` canonical surface base, `VSCodeAPI` typed signature
//!   enrichment, `EffectClaim`, then `RPC` under `Surface_Generated`,
//!   `Descriptors` under `ReactorCommands`, `DomainDescriptors` under
//!   `ReactorDomainCommands` and `Reverse` last) into one id-keyed map and
//!   return `Schema::new` over its values, which sorts by id and keeps one
//!   descriptor per id.
//! - The `VSCodeDts`, `EffectClaim` and `Reverse` sources are projections of
//!   the canonical generated `SurfaceDescriptor` rows through the single
//!   `super::Projection::From_SurfaceDescriptor` owner; `VSCodeAPI` enriches
//!   the canonical endpoints with typed signatures and fails closed when a
//!   typed API key has no canonical row (no API-only descriptor is inserted).
//!   There is no hand-maintained descriptor table in this plane.
//! - The same compilation pass records routing fact provenance for every
//!   `EffectClaim`, `RPC` and `Descriptors` row, including rows whose id is
//!   already owned by an earlier schema source. `Reverse` rows record no
//!   provenance, and `DomainDescriptors` rows record none either, so the
//!   routing catalog keeps its inbound endpoint set.
//! - `Current()` MUST build once per process and return the shared reference;
//!   `Provenance()` MUST return the provenance map of that same compilation.
//! - `summary()` MUST return `Current().summary()`; `find(id)` MUST look up
//!   `id` in `Current()`.
//!
//! ## Limits
//!
//! - `Build()` allocates a fresh schema (and drops its provenance) on every
//!   call; callers that want the process-wide instance use `Current()` and
//!   `Provenance()`.
//! - Without the optional features the corresponding sources contribute zero
//!   descriptors and zero provenance records; `Build` still succeeds.
//! - A typed `VSCodeAPI` key without a canonical `SurfaceDescriptor` row fails
//!   canonical compilation closed instead of adding a routing-only endpoint.

use std::sync::OnceLock;

use Reactor::Schema::Descriptor::Descriptor;
use Reactor::Schema::Schema::Schema;
use Reactor::Schema::SchemaSummary::SchemaSummary;

use super::Provenance::Provenance as ProvenanceMap;

/// Schema and routing provenance compiled together once per process.
struct Compiled {
	/// Canonical descriptors sorted by id.
	schema: Schema,

	/// Routing fact provenance of the same rows.
	provenance: ProvenanceMap,
}

/// Process-wide canonical schema compiled from embedded facts and generated
/// tables.
pub struct Canonical;

impl Canonical {
	/// Compile the canonical schema and routing provenance in one pass over
	/// every compiled fact source.
	fn Compile() -> (Schema, ProvenanceMap) {
		let mut Entries: BBTreeMap<String, Descriptor> = BBTreeMap::new();

		let mut Provenance = ProvenanceMap::new();

		super::VSCodeDts::Collect(&mut Entries);

		if let Err(Why) = super::VSCodeAPI::Enrich(&mut Entries) {
			panic!("IPC::ReactorSchema: {Why}");
		}

		super::EffectClaim::Collect(&mut Entries, &mut Provenance);

		#[cfg(feature = "Surface_Generated")]
		super::RPC::Collect(&mut Entries, &mut Provenance);

		#[cfg(feature = "ReactorCommands")]
		super::Descriptors::Collect(&mut Entries, &mut Provenance);

		#[cfg(feature = "ReactorDomainCommands")]
		super::DomainDescriptors::Collect(&mut Entries);

		super::Reverse::Collect(&mut Entries);

		(Schema::new(Entries.into_values().collect()), Provenance)
	}

	/// The shared compilation behind `Current()` and `Provenance()`.
	fn Compiled() -> &'static Compiled {
		static COMPILED: OnceLock<Compiled> = OnceLock::new();

		COMPILED.get_or_init(|| {
			let (schema, provenance) = Self::Compile();

			Compiled { schema, provenance }
		})
	}

	/// Build a fresh canonical schema from every compiled fact source.
	pub fn Build() -> Schema { Self::Compile().0 }

	/// The process-wide schema, built once on first access.
	pub fn Current() -> &'static Schema { &Self::Compiled().schema }

	/// Routing fact provenance of `Current()`, compiled in the same pass.
	pub fn Provenance() -> &'static ProvenanceMap {
		&Self::Compiled().provenance
	}

	/// Deterministic summary counts over `Current()`.
	pub fn summary() -> SchemaSummary { Self::Current().summary() }

	/// Look up one descriptor of `Current()` by exact id.
	pub fn find(ID: &str) -> Option<&'static Descriptor> {
		Self::Current().find(ID)
	}
}

use bbtree::unsync::BBTreeMap;