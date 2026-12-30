//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::Cache: content-addressed diagnostics query cache
//!
//! ## Contract
//!
//! - `KeyOf(Snapshot, Filter, RegistryRevision, Generation) -> u64`: computes
//!   the FNV-1a 64-bit value (`Hosted::Digest::Fnv64::Value`) over a canonical
//!   length-prefixed encoding of the diagnostics snapshot (owners in ascending
//!   order, URIs sorted within each owner, every marker field), the canonical
//!   filter value (object keys encoded in sorted order) and the
//!   suppression-registry revision and cache generation. Any change to stored
//!   markers, query filter or suppression rules therefore yields a different
//!   key, so the cache is self-invalidating even for state written outside the
//!   provider.
//! - `Get(Key) -> Option<Value>` / `Put(Key, Value)`: process-wide bounded
//!   cache (`Capacity` entries, oldest evicted first).
//! - `Generation() -> u64` / `Invalidate()`: `Invalidate` bumps the generation
//!   and clears every entry. The provider calls it after `SetDiagnostics`,
//!   `ClearDiagnostics` and `DisposeDiagnosticCollection` so entries are
//!   reclaimed and a pre-mutation key can never hit again.
//!
//! ## Limits
//!
//! - 64-bit FNV-1a fingerprints are best-effort; `Generation` guards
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
pub(crate) fn Generation() -> u64 { M!(Locked(Shared())).Generation }

/// Returns the cached value for `Key`, if present.
pub(crate) fn Get(Key:u64) -> Option<Value> {
	M!(Locked(Shared()))
		.Entries
		.iter()
		.find(|(Stored, _)| *Stored == Key)
		.map(|(_, Cached)| Cached.clone())
}

/// Stores `Cached` under `Key`, replacing an existing entry or evicting the
/// oldest entry when the cache is full.
pub(crate) fn Put(Key:u64, Cached:Value) {
	let mut Guard = M!(Locked(Shared()));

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
	let mut Guard = M!(Locked(Shared()));

	Guard.Entries.clear();

	Guard.Generation = Guard.Generation.wrapping_add(1);
}

fn Push_U64(Material:&mut Vec<u8>, Value:u64) {
	Material.extend_from_slice(&Value.to_be_bytes());
}

fn Push_Length(Material:&mut Vec<u8>, Length:usize) {
	Push_U64(Material, Length as u64);
}

fn Push_Text(Material:&mut Vec<u8>, Text:&str) {
	Push_Length(Material, Text.len());

	Material.extend_from_slice(Text.as_bytes());
}

fn HashOptionalText(Material:&mut Vec<u8>, Raw:&Option<String>) {
	match Raw {
		Some(Text) => {
			Material.push(1);

			Push_Text(Material, Text);
		},

		None => Material.push(0),
	}
}

fn HashOptionalValue(Material:&mut Vec<u8>, Raw:&Option<Value>) {
	match Raw {
		Some(Value) => {
			Material.push(1);

			HashValue(Material, Value);
		},

		None => Material.push(0),
	}
}

fn HashValue(Material:&mut Vec<u8>, Raw:&Value) {
	match Raw {
		Value::Null => Material.push(0),

		Value::Bool(Flag) => {
			Material.push(1);

			Material.push(u8::from(*Flag));
		},

		Value::Number(Number) => {
			Material.push(2);

			Push_Text(Material, &Number.to_string());
		},

		Value::String(Text) => {
			Material.push(3);

			Push_Text(Material, Text);
		},

		Value::Array(Items) => {
			Material.push(4);

			Push_Length(Material, Items.len());

			for Item in Items {
				HashValue(Material, Item);
			}
		},

		Value::Object(Map) => {
			Material.push(5);

			Push_Length(Material, Map.len());

			let mut Keys:Vec<&String> = Map.keys().collect();

			Keys.sort();

			for Key in Keys {
				Push_Text(Material, Key);

				if let Some(Item) = Map.get(Key) {
					HashValue(Material, Item);
				}
			}
		},
	}
}

fn HashMarker(Material:&mut Vec<u8>, Marker:&MarkerDataDTO) {
	Push_U64(Material, u64::from(Marker.Severity));

	Push_Text(Material, &Marker.Message);

	Push_U64(Material, u64::from(Marker.StartLineNumber));

	Push_U64(Material, u64::from(Marker.StartColumn));

	Push_U64(Material, u64::from(Marker.EndLineNumber));

	Push_U64(Material, u64::from(Marker.EndColumn));

	HashOptionalText(Material, &Marker.Source);

	HashOptionalValue(Material, &Marker.Code);

	match Marker.ModelVersionID {
		Some(Version) => {
			Material.push(1);

			Push_U64(Material, Version);
		},

		None => Material.push(0),
	}

	HashOptionalValue(Material, &Marker.RelatedInformation);

	match &Marker.Tags {
		Some(Tags) => {
			Material.push(1);

			Push_Length(Material, Tags.len());

			for Tag in Tags {
				Push_U64(Material, u64::from(*Tag));
			}
		},

		None => Material.push(0),
	}

	HashOptionalText(Material, &Marker.Origin);
}

/// Computes the cache key for a snapshot and query filter.
pub(crate) fn KeyOf(
	Snapshot:&[(String, BBTreeMap<String, Vec<MarkerDataDTO>>)],

	Filter:Option<&Value>,

	RegistryRevision:u64,

	Generation:u64,
) -> u64 {
	let mut Material:Vec<u8> = Vec::new();

	Push_U64(&mut Material, Generation);

	Push_U64(&mut Material, RegistryRevision);

	match Filter {
		Some(FilterValue) => {
			Material.push(1);

			HashValue(&mut Material, FilterValue);
		},

		None => Material.push(0),
	}

	Push_Length(&mut Material, Snapshot.len());

	for (Owner, OwnerMap) in Snapshot {
		Push_Text(&mut Material, Owner);

		Push_Length(&mut Material, OwnerMap.len());

		let mut URIs:Vec<&String> = OwnerMap.keys().collect();

		URIs.sort();

		for URI in URIs {
			Push_Text(&mut Material, URI);

			if let Some(Markers) = OwnerMap.get(URI) {
				Push_Length(&mut Material, Markers.len());

				for Marker in Markers {
					HashMarker(&mut Material, Marker);
				}
			}
		}
	}

	Hosted::Digest::Fnv64::Value::Fn(&Material)
}

use std::sync::{Mutex, OnceLock};

use serde_json::Value;
use Common::Contract::Diagnostic::DTO::MarkerData::Struct as MarkerDataDTO;

use bbtree::unsync::BBTreeMap;
