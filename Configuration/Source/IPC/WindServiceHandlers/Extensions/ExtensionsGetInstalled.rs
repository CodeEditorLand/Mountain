//! # LibraryMountain::IPC::WindServiceHandlers::Extensions::ExtensionsGetInstalled: return workbench-shaped installed extensions
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `extensions:getInstalled(type?, profileLocation?, productVersion?)`;
//!   the optional second argument selects the profile-scoped persisted
//!   metadata entry (`<id>@<location>`, falling back to the base `<id>`) and
//!   bypasses the profile-agnostic per-type cache; wraps scanned manifests as
//!   `ILocalExtension[]` (identifier, manifest with publisher/name/version
//!   defaults, normalized location) and filters by type (0 System, 1 User, any
//!   other value all).
//! - `MUST` carry persisted install metadata onto the envelope:
//!   `targetPlatform` (from the DTO/platform folder suffix, `"undefined"` when
//!   universal), `preRelease`, `pinned`, `isApplicationScoped`,
//!   `isMachineScoped`, `isWorkspaceScoped`, `hasPreReleaseVersion`,
//!   `isPreReleaseVersion`, `publisherId`, `uuid`, `installedTimestamp`,
//!   `source` and `validations`, with the persisted metadata store overriding
//!   the scanned DTO fields.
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
//! - A call carrying a `profileLocation` bypasses the per-type cache and
//!   rebuilds from the scanned state on every call; the profile-agnostic
//!   response stays cached by type, and a profile-scoped request never
//!   overwrites that cache entry.
//! - `size` is the recursive on-disk size of the extension directory at the
//!   time the response is built (symlinks are not followed); a missing or
//!   unreadable location reports `0`. `updated`, `private` and
//!   `forceAutoUpdate` are fixed defaults.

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

	// `profileLocation` (argument 1) selects the profile-scoped metadata
	// entry; a call with a profile cannot use the profile-agnostic per-type
	// cache, so it builds fresh and does not overwrite the cached response.
	let ProfileLocation:Option<String> = Arguments
		.get(1)
		.filter(|Each| !Each.is_null())
		.map(|Each| match Each {
			Value::String(Text) => Text.clone(),

			Other => Other.to_string(),
		});

	// Fast path: return the cached response if it was built against the
	// current scan generation. Capture the generation BEFORE reading any
	// extension state: if the scanner merges + bumps while this call is
	// building, the stored pair carries the stale generation and the next
	// call rebuilds.
	let CacheSlot = CacheIndex(TypeFilter);

	let GenerationAtRead = ScanGeneration.load(Ordering::SeqCst);

	if ProfileLocation.is_none() {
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

	let Persisted =
		crate::ExtensionManagement::Enablement::Metadata::All();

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

			let Size =
				crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationOf(
					&Manifest,
				)
				.and_then(
					crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::LocationPath,
				)
				.map(|Path| Directory_Size(&Path))
				.unwrap_or(0);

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

			// Persisted metadata (`<FiddeeRoot>/extensions.metadata.json`)
			// overrides the scanned metadata fields; `targetPlatform` stays
			// DTO-derived from the scanner/installer.
			let ScopedKey = ProfileLocation
				.as_ref()
				.map(|Location| format!("{}@{}", ID.to_lowercase(), Location));

			let Stored = ScopedKey
				.as_ref()
				.and_then(|Key| Persisted.get(Key))
				.or_else(|| Persisted.get(&ID.to_lowercase()))
				.cloned()
				.and_then(|Each| match Each {
					Value::Object(Fields) => Some(Fields),

					_ => None,
				});

			let Read_Bool = |Key:&str, Default:bool| -> bool {
				Stored
					.as_ref()
					.and_then(|Fields| Fields.get(Key))
					.and_then(Value::as_bool)
					.or_else(|| Manifest.get(Key).and_then(Value::as_bool))
					.unwrap_or(Default)
			};

			let Read_String = |Key:&str| -> Option<String> {
				Stored
					.as_ref()
					.and_then(|Fields| Fields.get(Key))
					.and_then(Value::as_str)
					.or_else(|| Manifest.get(Key).and_then(Value::as_str))
					.map(str::to_string)
			};

			let PreRelease = Read_Bool("preRelease", false);

			let Pinned = Read_Bool("pinned", false);

			let IsApplicationScoped =
				Read_Bool("isApplicationScoped", false);

			let IsMachineScoped = Read_Bool("isMachineScoped", false);

			let IsWorkspaceScoped = Read_Bool("isWorkspaceScoped", false);

			let HasPreReleaseVersion =
				Read_Bool("hasPreReleaseVersion", false);

			let IsPreReleaseVersion = Read_Bool("isPreReleaseVersion", false)
				|| Manifest
					.get("version")
					.and_then(Value::as_str)
					.map(
						crate::ExtensionManagement::Gallery::Is_PreRelease,
					)
					.unwrap_or(false);

			let TargetPlatform = Manifest
				.get("targetPlatform")
				.and_then(Value::as_str)
				.map(str::to_string)
				.filter(|Each| {
					!Each.is_empty()
						&& Each != "universal"
						&& Each != "undefined"
				})
				.unwrap_or_else(|| "undefined".to_string());

			let PublisherId = Stored
				.as_ref()
				.and_then(|Fields| Fields.get("publisherId"))
				.cloned()
				.or_else(|| Manifest.get("publisherId").cloned())
				.unwrap_or(Value::Null);

			let UUID = Read_String("uuid");

			let InstalledTimestamp = Stored
				.as_ref()
				.and_then(|Fields| Fields.get("installedTimestamp"))
				.and_then(Value::as_u64)
				.or_else(|| {
					Manifest
						.get("installedTimestamp")
						.and_then(Value::as_u64)
				});

			let Validations = Stored
				.as_ref()
				.and_then(|Fields| Fields.get("validations"))
				.cloned()
				.or_else(|| Manifest.get("validations").cloned())
				.filter(|Each| !Each.is_null())
				.unwrap_or_else(|| json!([]));

			let Source = Read_String("source").unwrap_or_else(|| {
				if IsBuiltin {
					"system".to_string()
				} else {
					"vsix".to_string()
				}
			});

			let mut Identifier = json!({ "id": ID });

			if let Some(UUID) = UUID {
				if let Value::Object(ref mut Fields) = Identifier {
					Fields.insert("uuid".to_string(), Value::String(UUID));
				}
			}

			let mut Envelope = json!({
				"forceAutoUpdate": false,
				"hasPreReleaseVersion": HasPreReleaseVersion,
				"identifier": Identifier,
				"isApplicationScoped": IsApplicationScoped,
				"isBuiltin": IsBuiltin,
				"isMachineScoped": IsMachineScoped,
				"isPreReleaseVersion": IsPreReleaseVersion,
				"isValid": true,
				"isWorkspaceScoped": IsWorkspaceScoped,
				"location": Location,
				"manifest": Manifest,
				"pinned": Pinned,
				"preRelease": PreRelease,
				"private": false,
				"publisherId": PublisherId,
				"size": Size,
				"source": Source,
				"targetPlatform": TargetPlatform,
				"type": ExtensionType,
				"updated": false,
				"validations": Validations,
			});

			if let Some(Timestamp) = InstalledTimestamp {
				if let Value::Object(ref mut Fields) = Envelope {
					Fields.insert(
						"installedTimestamp".to_string(),
						json!(Timestamp),
					);
				}
			}

			Some(Envelope)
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
	if !Wrapped.is_empty() && ProfileLocation.is_none() {
		*InstalledCache[CacheSlot].lock() =
			Some((GenerationAtRead, Response.clone()));
	}

	Ok(Response)
}

/// Recursive byte size of an extension directory, skipping symlinks. A missing
/// or unreadable path reports `0`.
fn Directory_Size(Path:&std::path::Path) -> u64 {
	let Ok(Metadata) = std::fs::metadata(Path) else {
		return 0;
	};

	if Metadata.is_file() {
		return Metadata.len();
	}

	let mut Total = 0u64;

	let mut Stack = vec![Path.to_path_buf()];

	while let Some(Directory) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Directory) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Ok(Kind) = Entry.file_type() else {
				continue;
			};

			if Kind.is_symlink() {
				continue;
			}

			if Kind.is_dir() {
				Stack.push(Entry.path());
			} else if Kind.is_file() {
				if let Ok(Meta) = Entry.metadata() {
					Total = Total.saturating_add(Meta.len());
				}
			}
		}
	}

	Total
}
