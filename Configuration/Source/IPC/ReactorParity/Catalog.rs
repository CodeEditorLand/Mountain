//! # LibraryMountain::IPC::ReactorParity::Catalog: canonical-schema routing catalog
//!
//! ## Contract
//!
//! - `Build()` projects every routing entry from
//!   `ReactorSchema::Canonical::Current()` and its compiled `Provenance()`: it
//!   iterates canonical descriptors, keeps those with a routing provenance
//!   record and derives `owner`, `sources`, `contract` and `candidates` from
//!   the descriptor metadata plus that record. It never iterates the generated
//!   fact tables itself.
//!   - `EffectClaim` provenance: owner = first claim domain, conservative
//!     `Kind::Unknown` contract, candidate `Legacy` / `"effect-claims:track"` /
//!     `Unverified`.
//!   - `RpcMethod` provenance: owner = shape, conservative contract; candidate
//!     `Native` / `"water:dispatch"` / `Unverified` when
//!     `Generated::RPC::Find_Dispatch(surface)` exists, then the side candidate
//!     from the canonical RPC descriptor (`ExtHost` -> `Delegate` /
//!     `"water:ext-host"`, `MainThread` -> `Native` / `"water:main-thread"`,
//!     anything else -> `Generic` / `"water:other"`, all `Unverified`).
//!   - `RpcDispatch` provenance: owner = shape, candidate `Native` /
//!     `"water:dispatch"` / `Unverified`.
//!   - `RpcHandler` provenance: owner = shape, the same side candidate as
//!     methods.
//!   - `RpcGap` provenance: owner = shape, no candidates. A gap row always
//!     wins: any candidate derived from other tables is removed so the surface
//!     stays a structured gap.
//!   - `Descriptor` provenance (only with `ReactorCommands`): owner =
//!     `"ReactorCommands"`, contract = the canonical descriptor contract
//!     (`ReadOnlyRequest` for a read/stat/exists/realpath wire verb and
//!     `Request` otherwise), candidates `Native` / `"reactor-commands:native"`
//!     / `Exact` requiring the descriptor capability, then `Legacy` /
//!     `"legacy:ipc"` / `Unverified`.
//! - Descriptor candidates lead; remaining candidates follow source order
//!   `EffectClaim`, `RpcMethod`, `RpcDispatch`, `RpcHandler` and are
//!   deduplicated by `(route, implementation, capability)`.
//! - `Plan::new` sorts surfaces by name; entries are kept in the same order so
//!   `find` can binary-search. Every `Surface` is built with
//!   `.requiring(Fidelity::Unverified)`: generated routes declare only
//!   `Unverified` evidence, so `Policy::Compatible()` can select them while
//!   `Policy::Parity()` (minimum `Equivalent`) rejects them as gaps.
//! - `Current()` builds the catalog once per process; `available()` returns
//!   `ReactorCommands::Plan::Available::Fn()` with `ReactorCommands`, else an
//!   empty set.
//! - `summary()` computes and caches the runtime parity `Summary`;
//!   `resolve(name, policy)` resolves against the catalog's availability.
//! - Without the `ReactorSchema` feature (a standalone `ReactorParity` build)
//!   the gated `Legacy` child reproduces the pre-unification table-direct
//!   merge; every `ReactorBackend` and product build uses the canonical path.
//!
//! ## Limits
//!
//! - RPC facts are compiled into the schema only with `Water_Generated`;
//!   descriptors only with `ReactorCommands`. Without them the catalog still
//!   builds from the remaining schema descriptors and the affected source
//!   counts are zero.
//! - Declared fidelity is not behavioural proof; see the module limits.

use std::sync::OnceLock;

use Reactor::{
	Capability::CapabilitySet,
	Routing::{
		Candidate,
		Contract,
		Decision,
		Fidelity,
		Kind,
		Plan,
		Policy,
		Route,
		Surface,
	},
};

use super::{Entry::Entry, Source::Source, Summary::Summary};

#[cfg(not(feature = "ReactorSchema"))]
mod Legacy;

/// Runtime parity catalog projected from the canonical schema plane.
pub struct Catalog {

	/// Merged entries sorted by surface name.
	entries:Vec<Entry>,

	/// Routing plan mirroring `entries`.
	plan:Plan,

	/// Capability set `Catalog::available()` reported at build time.
	available:CapabilitySet,

	/// Lazily computed runtime parity summary.
	summary:OnceLock<Summary>,
}

impl Catalog {

	/// Build the catalog once per process and return the shared reference.
	pub fn Current() -> &'static Self {
		static CURRENT:OnceLock<Catalog> = OnceLock::new();

		CURRENT.get_or_init(Self::Build)
	}

	/// Capability ids whose native descriptor implementations are available.
	pub fn available() -> CapabilitySet {
		#[cfg(feature = "ReactorCommands")]
		let Available = crate::IPC::ReactorCommands::Plan::Available::Fn();

		#[cfg(not(feature = "ReactorCommands"))]
		let Available = CapabilitySet::new();

		Available
	}

	/// Build a fresh catalog from the canonical schema descriptors and their
	/// routing provenance.
	pub fn Build() -> Self {
		#[cfg(feature = "ReactorSchema")]
		let Entries = From_Canonical();

		#[cfg(not(feature = "ReactorSchema"))]
		let Entries = Legacy::Entries();

		let Plan = Plan::new(
			Entries
				.iter()
				.map(|Entry| {
					Surface::new(
						Entry.surface,

						Entry.owner,

						Entry.contract,

						Entry.candidates.clone(),
					)
					.requiring(Fidelity::Unverified)
				})
				.collect(),
		);

		let Available = Self::available();

		Self {
			entries:Entries,

			plan:Plan,

			available:Available,

			summary:OnceLock::new(),
		}
	}

	/// The merged routing plan sorted by surface name.
	pub fn plan(&self) -> &Plan { &self.plan }

	/// Every merged entry sorted by surface name.
	pub fn entries(&self) -> &[Entry] { &self.entries }

	/// Look up one merged entry by exact surface name.
	pub fn find(&self, Surface:&str) -> Option<&Entry> {
		self.entries
			.binary_search_by(|Entry| Entry.surface.cmp(Surface))
			.ok()
			.map(|Index| &self.entries[Index])
	}

	/// Provenance flags of one surface, or `None` when unlisted.
	pub fn sources_of(&self, Surface:&str) -> Option<Source> {
		self.find(Surface).map(|Entry| Entry.sources)
	}

	/// Cached runtime parity summary of the catalog.
	pub fn summary(&self) -> &Summary {
		self.summary.get_or_init(|| Summary::Build(self))
	}

	/// Resolve `Surface` against `Catalog::available()` under `Policy`.
	pub fn resolve(&self, Surface:&str, Policy:&Policy) -> Decision {
		self.plan.resolve(Surface, &self.available, Policy)
	}
}

/// Project every routed entry from the canonical schema and its provenance.
#[cfg(feature = "ReactorSchema")]
fn From_Canonical() -> Vec<Entry> {

	use crate::IPC::ReactorSchema::Canonical::Canonical;

	let Schema = Canonical::Current();

	let Provenance = Canonical::Provenance();

	let mut Entries:Vec<Entry> = Vec::with_capacity(Provenance.len());

	for Descriptor in Schema.iter() {
		let Some(Record) = Provenance.get(&Descriptor.id) else {
			continue;
		};

		let Sources = Map_Sources(Record.sources);

		let Contract = if Sources.contains(Source::Descriptor) {
			Record
				.contract
				.unwrap_or_else(|| Descriptor_Contract(&Descriptor.id))
		} else {
			Unknown_Contract()
		};

		let mut Candidates =
			Candidates_Of(Descriptor.id.as_str(), Sources, Record);

		if Sources.contains(Source::RpcGap) {
			Candidates.clear();
		}

		Entries.push(Entry {
			surface:Descriptor.id.as_str(),

			owner:Record.owner.as_str(),

			sources:Sources,

			contract:Contract,

			candidates:Candidates,
		});
	}

	Entries.sort_by(|Left, Right| Left.surface.cmp(Right.surface));

	Entries
}

/// Translate schema provenance flags into parity provenance flags.
#[cfg(feature = "ReactorSchema")]
fn Map_Sources(
	Sources:crate::IPC::ReactorSchema::Provenance::Sources,
) -> Source {

	use crate::IPC::ReactorSchema::Provenance::Sources as SchemaSources;

	let mut Out = Source::None();

	for (Schema, Parity) in [
		(SchemaSources::EffectClaim, Source::EffectClaim),

		(SchemaSources::RpcMethod, Source::RpcMethod),

		(SchemaSources::RpcDispatch, Source::RpcDispatch),

		(SchemaSources::RpcHandler, Source::RpcHandler),

		(SchemaSources::RpcGap, Source::RpcGap),

		(SchemaSources::Descriptor, Source::Descriptor),
	] {
		if Sources.contains(Schema) {
			Out = Out.union(Parity);
		}
	}

	Out
}

/// Candidate list in priority order for one canonical descriptor.
#[cfg(feature = "ReactorSchema")]
fn Candidates_Of(
	Surface:&'static str,

	Sources:Source,

	Record:&crate::IPC::ReactorSchema::Provenance::Record,
) -> Vec<Candidate> {

	let mut Candidates = Vec::new();

	if Sources.contains(Source::Descriptor) {
		if let Some(Capability) = Record.capability {
			Push_Candidate(
				&mut Candidates,

				Candidate::new(
					Route::Native,

					"reactor-commands:native",

					Fidelity::Exact,
				)
				.requiring(Capability),
			);
		}

		Push_Candidate(
			&mut Candidates,

			Candidate::new(Route::Legacy, "legacy:ipc", Fidelity::Unverified),
		);
	}

	if Sources.contains(Source::EffectClaim) {
		Push_Candidate(
			&mut Candidates,

			Candidate::new(
				Route::Legacy,

				"effect-claims:track",

				Fidelity::Unverified,
			),
		);
	}

	if Sources.contains(Source::RpcMethod) {
		if Has_Dispatch(Surface) {
			Push_Candidate(
				&mut Candidates,

				Candidate::new(
					Route::Native,

					"water:dispatch",

					Fidelity::Unverified,
				),
			);
		}

		Push_Candidate(
			&mut Candidates,

			Side_Candidate(Record.side.unwrap_or("")),
		);
	}

	if Sources.contains(Source::RpcDispatch) {
		Push_Candidate(
			&mut Candidates,

			Candidate::new(
				Route::Native,

				"water:dispatch",

				Fidelity::Unverified,
			),
		);
	}

	if Sources.contains(Source::RpcHandler) {
		Push_Candidate(
			&mut Candidates,

			Side_Candidate(Record.side.unwrap_or("")),
		);
	}

	Candidates
}

/// Whether a generated dispatch row names `Surface`.
#[cfg(all(feature = "ReactorSchema", feature = "Water_Generated"))]
fn Has_Dispatch(Surface:&str) -> bool {

	crate::Generated::RPC::Find_Dispatch(Surface).is_some()
}

/// Without compiled RPC tables no dispatch row can exist.
#[cfg(all(feature = "ReactorSchema", not(feature = "Water_Generated")))]
fn Has_Dispatch(_Surface:&str) -> bool { false }

/// Conservative contract for generated surfaces whose shape is unclassified.
const fn Unknown_Contract() -> Contract {

	Contract {
		kind:Kind::Unknown,

		ordered:true,

		cancellable:true,

		mutating:true,

		idempotent:false,
	}
}

/// Descriptor contract inferred from the wire verb; unknown verbs stay
/// conservative (`Request`, mutating).
#[cfg(any(feature = "ReactorSchema", feature = "ReactorCommands"))]
fn Descriptor_Contract(Wire:&str) -> Contract {

	let Verb = Wire.rsplit(':').next().unwrap_or(Wire);

	let ReadOnly = ["read", "stat", "exists", "realpath"]
		.iter()
		.any(|Prefix| Verb.starts_with(Prefix));

	if ReadOnly { Contract::ReadOnlyRequest() } else { Contract::Request() }
}

/// Side-derived default candidate for generated RPC method and handler rows.
#[cfg(any(feature = "ReactorSchema", feature = "Water_Generated"))]
fn Side_Candidate(Side:&str) -> Candidate {

	match Side {
		"ExtHost" => {
			Candidate::new(
				Route::Delegate,

				"water:ext-host",

				Fidelity::Unverified,
			)
		},

		"MainThread" => {
			Candidate::new(
				Route::Native,

				"water:main-thread",

				Fidelity::Unverified,
			)
		},

		_ => {
			Candidate::new(Route::Generic, "water:other", Fidelity::Unverified)
		},
	}
}

/// Append `Candidate` unless `(route, implementation, capability)` is present.
fn Push_Candidate(Candidates:&mut Vec<Candidate>, Candidate:Candidate) {

	let Duplicate = Candidates.iter().any(|Existing| {
		Existing.route == Candidate.route
			&& Existing.implementation == Candidate.implementation
			&& Existing.capability == Candidate.capability
	});

	if !Duplicate {
		Candidates.push(Candidate);
	}
}
