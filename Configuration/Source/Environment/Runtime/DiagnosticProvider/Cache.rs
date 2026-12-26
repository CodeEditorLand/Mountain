//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::Cache: content-addressed diagnostics query cache
//!
//! ## Contract
//!
//! - `KeyOf(Snapshot, Filter, RegistryRevision, Generation) -> u64`: hashes the
//!   diagnostics snapshot (owners in ascending order, URIs sorted within each
//!   owner, every marker field), the canonical filter value (object keys hashed
//!   in sorted order) and the suppression-registry revision and cache
//!   generation. Any change to stored markers, query filter or suppression
//!   rules therefore yields a different key, so the cache is self-invalidating
//!   even for state written outside the provider.
//! - `Get(Key) -> Option<Value>` / `Put(Key, Value)`: process-wide bounded
//!   cache (`Capacity` entries, oldest evicted first).
//! - `Generation() -> u64` / `Invalidate()`: `Invalidate` bumps the generation
//!   and clears every entry. The provider calls it after `SetDiagnostics`,
//!   `ClearDiagnostics` and `DisposeDiagnosticCollection` so entries are
//!   reclaimed and a pre-mutation key can never hit again.
//!
//! ## Limits
//!
//! - 64-bit `DefaultHasher` fingerprints are best-effort; `Generation` guards
//!   provider-driven mutations, and a collision after an out-of-band direct
//!   state write is theoretically possible but negligible in practice.
//! - History queries bypass the cache because history changes independently of
//!   the current diagnostics snapshot; export queries bypass it too so export
//!   telemetry always reports live counts.
//! - Cached values are cloned `serde_json::Value` results; the cache is
//!   in-memory only and does not persist across process restarts.

/// Maximum number of cached query results kept.
const Capacity:usize = 64;

struct State {
	Entries:Vec<(u64, Value)>,

	Generation:u64,
}

fn Shared() -> &'static Mutex<State> {
	static SharedCache:OnceLock<Mutex<State>> = OnceLock::new();

	SharedCache
		.get_or_init(|| Mutex::new(State { Entries:Vec::new(), Generation:0 }))
}

/// Current cache generation; bumps on every `Invalidate`.
pub(crate) fn Generation() -> u64 {
	Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner()).Generation
}

/// Returns the cached value for `Key`, if present.
pub(crate) fn Get(Key:u64) -> Option<Value> {
	let Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard
		.Entries
		.iter()
		.find(|(Stored, _)| *Stored == Key)
		.map(|(_, Cached)| Cached.clone())
}

/// Stores `Cached` under `Key`, replacing an existing entry or evicting the
/// oldest entry when the cache is full.
pub(crate) fn Put(Key:u64, Cached:Value) {
	let mut Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if let Some(Existing) =
		Guard.Entries.iter_mut().find(|(Stored, _)| *Stored == Key)
	{
		Existing.1 = Cached;

		return;
	}

	if Guard.Entries.len() >= Capacity {
		Guard.Entries.remove(0);
	}

	Guard.Entries.push((Key, Cached));
}

/// Drops every cached entry and bumps the generation.
pub(crate) fn Invalidate() {
	let mut Guard =
		Shared().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.Entries.clear();

	Guard.Generation = Guard.Generation.wrapping_add(1);
}

fn HashOptionalValue(State:&mut DefaultHasher, Raw:&Option<Value>) {
	match Raw {
		Some(Value) => {
			1u8.hash(State);

			HashValue(State, Value);
		},

		None => 0u8.hash(State),
	}
}

fn HashValue(State:&mut DefaultHasher, Raw:&Value) {
	match Raw {
		Value::Null => 0u8.hash(State),

		Value::Bool(Flag) => {
			1u8.hash(State);

			Flag.hash(State);
		},

		Value::Number(Number) => {
			2u8.hash(State);

			Number.to_string().hash(State);
		},

		Value::String(Text) => {
			3u8.hash(State);

			Text.hash(State);
		},

		Value::Array(Items) => {
			4u8.hash(State);

			Items.len().hash(State);

			for Item in Items {
				HashValue(State, Item);
			}
		},

		Value::Object(Map) => {
			5u8.hash(State);

			Map.len().hash(State);

			let mut Keys:Vec<&String> = Map.keys().collect();

			Keys.sort();

			for Key in Keys {
				Key.hash(State);

				if let Some(Item) = Map.get(Key) {
					HashValue(State, Item);
				}
			}
		},
	}
}

fn HashMarker(State:&mut DefaultHasher, Marker:&MarkerDataDTO) {
	Marker.Severity.hash(State);

	Marker.Message.hash(State);

	Marker.StartLineNumber.hash(State);

	Marker.StartColumn.hash(State);

	Marker.EndLineNumber.hash(State);

	Marker.EndColumn.hash(State);

	Marker.Source.hash(State);

	HashOptionalValue(State, &Marker.Code);

	Marker.ModelVersionID.hash(State);

	HashOptionalValue(State, &Marker.RelatedInformation);

	Marker.Tags.hash(State);

	Marker.Origin.hash(State);
}

/// Computes the cache key for a snapshot and query filter.
pub(crate) fn KeyOf(
	Snapshot:&[(String, HashMap<String, Vec<MarkerDataDTO>>)],

	Filter:Option<&Value>,

	RegistryRevision:u64,

	Generation:u64,
) -> u64 {
	let mut Hasher = DefaultHasher::new();

	Generation.hash(&mut Hasher);

	RegistryRevision.hash(&mut Hasher);

	match Filter {
		Some(FilterValue) => {
			1u8.hash(&mut Hasher);

			HashValue(&mut Hasher, FilterValue);
		},

		None => 0u8.hash(&mut Hasher),
	}

	Snapshot.len().hash(&mut Hasher);

	for (Owner, OwnerMap) in Snapshot {
		Owner.hash(&mut Hasher);

		OwnerMap.len().hash(&mut Hasher);

		let mut Uris:Vec<&String> = OwnerMap.keys().collect();

		Uris.sort();

		for Uri in Uris {
			Uri.hash(&mut Hasher);

			if let Some(Markers) = OwnerMap.get(Uri) {
				Markers.len().hash(&mut Hasher);

				for Marker in Markers {
					HashMarker(&mut Hasher, Marker);
				}
			}
		}
	}

	Hasher.finish()
}

use std::{
	collections::{HashMap, hash_map::DefaultHasher},
	hash::{Hash, Hasher},
	sync::{Mutex, OnceLock},
};

use serde_json::Value;

use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
