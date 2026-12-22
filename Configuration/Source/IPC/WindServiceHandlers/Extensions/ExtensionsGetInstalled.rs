//! # LibraryMountain::IPC::WindServiceHandlers::Extensions::ExtensionsGetInstalled: return workbench-shaped installed extensions
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `extensions:getInstalled(type?)`; wraps scanned manifests as
//!   `ILocalExtension[]` (identifier, manifest with publisher/name/version
//!   defaults, normalized location) and filters by type (0 System, 1 User, any
//!   other value all).
//! - `BumpScanGeneration() -> ()`: advances the scan generation, invalidating
//!   every cached response.
//! - `MUST` cache only non-empty responses, keyed by type filter and tagged
//!   with the generation captured before reading extension state.
//! - `MUST` await `ScanReady` (5 s cap) when the registry is empty, subscribing
//!   before `GetExtensions` so a notification cannot be lost.
//! - Refuses a `GetExtensions` failure by returning `"extensions:getInstalled
//!   failed: ..."` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The 5 s wait does not guarantee the background scan finishes; an empty
//!   result after the cap is returned and not cached.
//! - Does not supply real size, publisher id or validation data; wrapper fields
//!   are fixed defaults.

use std::{
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::Duration,
};

use Common::{ExtensionManagement, ExtensionManagement::Trait as _};
use parking_lot::Mutex;
use serde_json::{Value, json};

use crate::{
	IPC::URIComponents::Normalize::Fn as NormalizeURI,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Type filter value for built-in (system) extensions.
const ExtensionTypeSystem:u8 = 0;

/// Type filter value for user-installed extensions.
const ExtensionTypeUser:u8 = 1;

/// Maximum time to wait for the scanner's `ScanReady` signal.
const ScanWaitCapMilliseconds:u64 = 5000;

/// Per-type cached `ILocalExtension[]` responses.
///
/// Building the `ILocalExtension[]` once per type and returning the cached
/// `Value` on subsequent calls avoids re-serializing ~1.8 MB on every
/// `getInstalled` call. Keyed by type filter: index 0 = none (all), 1 = System
/// (0), 2 = User (1).
///
/// Each slot stores the `ScanGeneration` it was built against and is valid only
/// while that generation is current. The scanner notifies `ScanReady` as soon
/// as the pre-baked (builtins-only) manifest cache lands and merges the
/// user-path scan results afterwards in the background; a builtins-only
/// response cached during that window must not survive the merge, so the
/// scanner bumps the generation and the next call rebuilds from the merged map.
static InstalledCache:[Mutex<Option<(u64, Value)>>; 3] =
	[Mutex::new(None), Mutex::new(None), Mutex::new(None)];

/// Monotonic generation counter for `ScannedExtensions` content.
///
/// Bumped by the extension scanner whenever the map changes after `ScanReady`
/// has fired (supplementary user-path merge, full-scan completion, rescans).
static ScanGeneration:AtomicU64 = AtomicU64::new(0);

/// Invalidates every cached `extensions:getInstalled` response by advancing
/// the scan generation. Called by the extension scanner after it merges new
/// results into `ScannedExtensions`.
pub fn BumpScanGeneration() { ScanGeneration.fetch_add(1, Ordering::SeqCst); }

/// Maps an optional type filter to its cache slot.
fn CacheIndex(TypeFilter:Option<u8>) -> usize {
	match TypeFilter {
		None => 0,

		Some(ExtensionTypeSystem) => 1,

		Some(ExtensionTypeUser) => 2,

		Some(_) => 0,
	}
}

/// Returns scanned extensions as `ILocalExtension[]`, optionally filtered by
/// type.
///
/// # Errors
///
/// Returns an error string prefixed `extensions:getInstalled failed` when the
/// extension registry cannot be read.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TypeFilter:Option<u8> =
		M!(Arguments |> First |> Numbered |> Map(|N| N as u8));

	// Fast path: return the cached response if it was built against the
	// current scan generation. Capture the generation BEFORE reading any
	// extension state: if the scanner merges + bumps while this call is
	// building, the stored pair carries the stale generation and the next
	// call rebuilds.
	let CacheSlot = CacheIndex(TypeFilter);

	let GenerationAtRead = ScanGeneration.load(Ordering::SeqCst);

	{
		match InstalledCache[CacheSlot].lock().as_ref() {
			Some((Generation, Cached)) => {
				if *Generation == GenerationAtRead {
					dev_log!(
						"extensions",
						"extensions:getInstalled type={:?} returning {} \
						 entries (cache hit, generation {})",
						TypeFilter,
						M!(Cached |> Arrayed |> Map(|A| A.len()) |> Default),
						GenerationAtRead
					);

					return Ok(Cached.clone());
				}
			},

			_ => {},
		}
	}

	// Subscribe to the scan-ready notify BEFORE calling GetExtensions() to
	// close the TOCTOU window: if the scan completes between GetExtensions()
	// returning empty and notified() being registered, the signal would be
	// lost (Notify does not latch) and we'd wait the full 5 s timeout.
	let ScanReady =
		RunTime.Environment.ApplicationState.Extension.ScanReady.clone();

	let NotifyFuture = ScanReady.notified();

	let mut Extensions =
		RunTime.Environment.GetExtensions().await.map_err(|Error| {
			format!("extensions:getInstalled failed: {}", Error)
		})?;

	if Extensions.is_empty() {
		let Notified = tokio::time::timeout(
			Duration::from_millis(ScanWaitCapMilliseconds),
			NotifyFuture,
		)
		.await;

		Extensions =
			RunTime.Environment.GetExtensions().await.map_err(|Error| {
				format!("extensions:getInstalled failed: {}", Error)
			})?;

		match Notified {
			Ok(()) => {
				dev_log!(
					"extensions",
					"extensions:getInstalled: scan-ready signal received, {} \
					 entries available",
					Extensions.len()
				);
			},

			Err(_) => {
				dev_log!(
					"extensions",
					"warn: extensions:getInstalled: scan-ready timed out \
					 after {}ms; {} entries available",
					ScanWaitCapMilliseconds,
					Extensions.len()
				);
			},
		}
	}

	let Wrapped:Vec<Value> = Extensions
		.into_iter()
		.filter_map(|Manifest| {
			let IsBuiltin =
				M!(Manifest |> Key("isBuiltin") |> Flagged |> Or(true));

			let ExtensionType =
				if IsBuiltin { ExtensionTypeSystem } else { ExtensionTypeUser };

			match TypeFilter {
				Some(Wanted)
					if Wanted == ExtensionTypeSystem
						|| Wanted == ExtensionTypeUser =>
				{
					if Wanted != ExtensionType {
						return None;
					}
				},

				_ => {},
			}

			let Publisher = M!(Manifest
				|> Key("publisher")
				|> Texted
				|> Filtered(|S| !S.is_empty())
				|> Or("unknown"))
			.to_string();

			let Name = M!(Manifest
				|> Key("name")
				|> Texted
				|> Filtered(|S| !S.is_empty())
				|> Or("unknown"))
			.to_string();

			let ID = format!("{}.{}", Publisher, Name);

			// Read the DTO location through the shared helper so a legacy
			// `{ path }`/`{ external }` object and the canonical `file://`
			// string both arrive as a decodable URL string.
			let RawLocation =
				crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationOf(
					&Manifest,
				)
				.and_then(
					crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationURI,
				)
				.map(Value::String);

			let Location = NormalizeURI(RawLocation.as_ref());

			let mut Manifest = match Manifest {
				Value::Object(_) => Manifest,
				_ => json!({}),
			};

			match Manifest {
				Value::Object(ref mut Map) => {
					Map.insert(
						"extensionLocation".to_string(),
						Location.clone(),
					);

					Map.entry("publisher".to_string())
						.or_insert_with(|| json!(Publisher.clone()));

					Map.entry("name".to_string())
						.or_insert_with(|| json!(Name.clone()));

					Map.entry("version".to_string())
						.or_insert_with(|| json!("0.0.0"));
				},

				_ => {},
			}

			Some(json!({
				"forceAutoUpdate": false,
				"hasPreReleaseVersion": false,
				"identifier": { "id": ID },
				"isApplicationScoped": false,
				"isBuiltin": IsBuiltin,
				"isMachineScoped": false,
				"isPreReleaseVersion": false,
				"isValid": true,
				"isWorkspaceScoped": false,
				"location": Location,
				"manifest": Manifest,
				"pinned": false,
				"preRelease": false,
				"private": false,
				"publisherId": null,
				"size": 0,
				"source": if IsBuiltin { "system" } else { "vsix" },
				"targetPlatform": "undefined",
				"type": ExtensionType,
				"updated": false,
				"validations": [],
			}))
		})
		.collect();

	dev_log!(
		"extensions",
		"extensions:getInstalled type={:?} returning {} \
		 ILocalExtension-shaped entries",
		TypeFilter,
		Wrapped.len()
	);

	let Response = json!(Wrapped);

	// Only cache non-empty responses - an empty response on first call
	// (timeout) shouldn't poison the cache for subsequent calls that would
	// get real data. Stored against the generation captured before the
	// state read so a concurrent scanner merge invalidates this entry.
	if !Wrapped.is_empty() {
		*InstalledCache[CacheSlot].lock() =
			Some((GenerationAtRead, Response.clone()));
	}

	Ok(Response)
}
