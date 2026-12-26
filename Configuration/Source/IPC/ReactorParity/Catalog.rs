//! # LibraryMountain::IPC::ReactorParity::Catalog: merged generative routing catalog
//!
//! ## Contract
//!
//! - `Build()` reads every compiled generated fact table and merges its rows by
//!   surface name into one `Entry` per surface:
//!   - `EffectClaims::Rows`: owner = domain, conservative `Kind::Unknown`
//!     contract, candidate `Legacy` / `"effect-claims:track"` / `Unverified`.
//!   - `Generated::RPC::METHODS`: owner = shape, conservative contract;
//!     candidate `Native` / `"water:dispatch"` / `Unverified` when a matching
//!     `Dispatch_Method(Shape, Method)` exists, then the side candidate
//!     (`ExtHost` -> `Delegate` / `"water:ext-host"`, `MainThread` -> `Native`
//!     / `"water:main-thread"`, anything else -> `Generic` / `"water:other"`,
//!     all `Unverified`).
//!   - `Generated::RPC::DISPATCH` rows not already added by `METHODS`: owner =
//!     shape, candidate `Native` / `"water:dispatch"` / `Unverified`.
//!   - `Generated::RPC::HANDLERS`: owner = shape, the same side candidate as
//!     methods.
//!   - `Generated::RPC::GAPS`: owner = shape, no candidates. A gap row always
//!     wins: any candidate merged from other tables is removed so the surface
//!     stays a structured gap.
//!   - `ReactorCommands::Descriptor::All::Fn()` (only with `ReactorCommands`):
//!     owner = `"ReactorCommands"`, contract = `ReadOnlyRequest` for a
//!     read/stat/exists/realpath wire verb and `Request` otherwise, candidates
//!     `Native` / `"reactor-commands:native"` / `Exact` requiring the
//!     descriptor capability, then `Legacy` / `"legacy:ipc"` / `Unverified`.
//! - Merge order is `EffectClaims`, `METHODS`, `DISPATCH`, `HANDLERS`, `GAPS`,
//!   `Descriptors`. Merging unions `sources`, keeps the first non-empty
//!   `owner`, prefers the descriptor `contract` when a descriptor contributed,
//!   places descriptor candidates first, and deduplicates candidates by
//!   `(route, implementation, capability)`.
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
//!
//! ## Limits
//!
//! - RPC facts are compiled only with `Water_Generated`; descriptors only with
//!   `ReactorCommands`. Without them the catalog still builds from the
//!   remaining tables and the affected source counts are zero.
//! - Declared fidelity is not behavioural proof; see the module limits.

use std::{collections::BTreeMap, sync::OnceLock};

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

/// Runtime parity catalog merged from every compiled generated fact table.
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

	/// Build a fresh catalog from the compiled generated fact tables.
	pub fn Build() -> Self {
		let mut Entries:BTreeMap<&'static str, Entry> = BTreeMap::new();

		for &(Domain, Method, _) in crate::EffectClaims::Rows {
			Merge(
				&mut Entries,
				Entry {
					surface:Method,
					owner:Domain,
					sources:Source::EffectClaim,
					contract:Unknown_Contract(),
					candidates:vec![Candidate::new(
						Route::Legacy,
						"effect-claims:track",
						Fidelity::Unverified,
					)],
				},
			);
		}

		#[cfg(feature = "Water_Generated")]
		Collect_Rpc(&mut Entries);

		#[cfg(feature = "ReactorCommands")]
		Collect_Descriptors(&mut Entries);

		// An explicit generated gap row always wins over candidates merged
		// from handler, method or dispatch rows for the same surface.
		#[cfg(feature = "Water_Generated")]
		for Gap in crate::Generated::RPC::GAPS {
			if let Some(Entry) = Entries.get_mut(Gap.Surface) {
				Entry.candidates.clear();
			}
		}

		let Entries:Vec<Entry> = Entries.into_values().collect();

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
#[cfg(feature = "ReactorCommands")]
fn Descriptor_Contract(Wire:&'static str) -> Contract {
	let Verb = Wire.rsplit(':').next().unwrap_or(Wire);

	let ReadOnly = ["read", "stat", "exists", "realpath"]
		.iter()
		.any(|Prefix| Verb.starts_with(Prefix));

	if ReadOnly { Contract::ReadOnlyRequest() } else { Contract::Request() }
}

/// Side-derived default candidate for generated RPC method and handler rows.
#[cfg(feature = "Water_Generated")]
fn Side_Candidate(Side:&'static str) -> Candidate {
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

/// Merge every `Generated::RPC` table into `Entries`.
#[cfg(feature = "Water_Generated")]
fn Collect_Rpc(Entries:&mut BTreeMap<&'static str, Entry>) {
	use crate::Generated::RPC;

	for Method in RPC::METHODS {
		let mut Candidates = Vec::new();

		if RPC::Dispatch_Method(Method.Shape, Method.Method).is_some() {
			Candidates.push(Candidate::new(
				Route::Native,
				"water:dispatch",
				Fidelity::Unverified,
			));
		}

		Candidates.push(Side_Candidate(Method.Side));

		Merge(
			Entries,
			Entry {
				surface:Method.Surface,
				owner:Method.Shape,
				sources:Source::RpcMethod,
				contract:Unknown_Contract(),
				candidates:Candidates,
			},
		);
	}

	for Dispatch in RPC::DISPATCH {
		Merge(
			Entries,
			Entry {
				surface:Dispatch.Surface,
				owner:Dispatch.Shape,
				sources:Source::RpcDispatch,
				contract:Unknown_Contract(),
				candidates:vec![Candidate::new(
					Route::Native,
					"water:dispatch",
					Fidelity::Unverified,
				)],
			},
		);
	}

	for Handler in RPC::HANDLERS {
		Merge(
			Entries,
			Entry {
				surface:Handler.Surface,
				owner:Handler.Shape,
				sources:Source::RpcHandler,
				contract:Unknown_Contract(),
				candidates:vec![Side_Candidate(Handler.Side)],
			},
		);
	}

	for Gap in RPC::GAPS {
		Merge(
			Entries,
			Entry {
				surface:Gap.Surface,
				owner:Gap.Shape,
				sources:Source::RpcGap,
				contract:Unknown_Contract(),
				candidates:Vec::new(),
			},
		);
	}
}

/// Merge every compiled command descriptor into `Entries`.
#[cfg(feature = "ReactorCommands")]
fn Collect_Descriptors(Entries:&mut BTreeMap<&'static str, Entry>) {
	for Descriptor in crate::IPC::ReactorCommands::Descriptor::All::Fn() {
		Merge(
			Entries,
			Entry {
				surface:Descriptor.wire,
				owner:"ReactorCommands",
				sources:Source::Descriptor,
				contract:Descriptor_Contract(Descriptor.wire),
				candidates:vec![
					Candidate::new(
						Route::Native,
						"reactor-commands:native",
						Fidelity::Exact,
					)
					.requiring(Descriptor.capability),
					Candidate::new(
						Route::Legacy,
						"legacy:ipc",
						Fidelity::Unverified,
					),
				],
			},
		);
	}
}

/// Merge one contribution into `Entries` by surface name.
fn Merge(Entries:&mut BTreeMap<&'static str, Entry>, Contribution:Entry) {
	use std::collections::btree_map::Entry as MapEntry;

	match Entries.entry(Contribution.surface) {
		MapEntry::Vacant(Position) => {
			Position.insert(Contribution);
		},

		MapEntry::Occupied(mut Position) => {
			let Existing = Position.get_mut();

			let Incoming_Descriptor =
				Contribution.sources.contains(Source::Descriptor);

			Existing.sources = Existing.sources.union(Contribution.sources);

			if Existing.owner.is_empty() && !Contribution.owner.is_empty() {
				Existing.owner = Contribution.owner;
			}

			if Incoming_Descriptor {
				// Descriptor candidates lead, then previously merged ones.
				Existing.contract = Contribution.contract;

				let mut Candidates = Contribution.candidates;

				for Candidate in Existing.candidates.drain(..) {
					Push_Candidate(&mut Candidates, Candidate);
				}

				Existing.candidates = Candidates;
			} else {
				for Candidate in Contribution.candidates {
					Push_Candidate(&mut Existing.candidates, Candidate);
				}
			}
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
