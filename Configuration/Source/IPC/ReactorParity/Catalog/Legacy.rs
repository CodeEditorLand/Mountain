//! # LibraryMountain::IPC::ReactorParity::Catalog::Legacy: table-direct fallback without ReactorSchema
//!
//! ## Contract
//!
//! - Compiled only when feature `ReactorSchema` is disabled (a standalone
//!   `ReactorParity` build). With `ReactorSchema` enabled, including every
//!   `ReactorBackend` build, `Catalog::Build` projects from
//!   `ReactorSchema::Canonical` and this module is absent.
//! - `Entries()` reproduces the pre-unification merge over
//!   `EffectClaims::Rows`, the `Generated::RPC` tables and
//!   `ReactorCommands::Descriptor::All::Fn()` in precedence order.
//!
//! ## Limits
//!
//! - Compatibility shim only; it is not the single-source path and MUST NOT
//!   gain new routing policy.

use std::collections::BTreeMap;

use Reactor::Routing::{Candidate, Fidelity, Route};

use super::{Push_Candidate, Unknown_Contract};

use crate::IPC::ReactorParity::{Entry::Entry, Source::Source};

/// Build the merged entries directly from the generated fact tables.
pub fn Entries() -> Vec<Entry> {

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
	Collect_RPC(&mut Entries);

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

	Entries.into_values().collect()
}

/// Merge every `Generated::RPC` table into `Entries`.
#[cfg(feature = "Water_Generated")]
fn Collect_RPC(Entries:&mut BTreeMap<&'static str, Entry>) {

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

		Candidates.push(super::Side_Candidate(Method.Side));

		Merge(
			Entries,

			Entry {
				surface:Method.Surface,
				owner:Method.Shape,
				sources:Source::RPCMethod,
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
				sources:Source::RPCDispatch,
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
				sources:Source::RPCHandler,
				contract:Unknown_Contract(),
				candidates:vec![super::Side_Candidate(Handler.Side)],
			},
		);
	}

	for Gap in RPC::GAPS {
		Merge(
			Entries,

			Entry {
				surface:Gap.Surface,
				owner:Gap.Shape,
				sources:Source::RPCGap,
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
				contract:super::Descriptor_Contract(Descriptor.wire),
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
