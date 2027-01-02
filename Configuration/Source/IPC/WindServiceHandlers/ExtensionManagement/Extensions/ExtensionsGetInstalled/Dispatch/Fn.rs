//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetInstalled::Dispatch::Fn: return workbench-shaped installed extensions

/// Returns scanned extensions as `ILocalExtension[]`, optionally filtered by
/// type.
///
/// # Errors
///
/// Returns an error string prefixed `extensions:getInstalled failed` when the
/// extension registry cannot be read.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let TypeFilter: Option<u8> =
		M!(Arguments |> First |> Numbered |> Map(|N| N as u8));

	// `profileLocation` (argument 1) selects the profile-scoped metadata
	// entry; a call with a profile cannot use the profile-agnostic per-type
	// cache, so it builds fresh and does not overwrite the cached response.
	let ProfileLocation: Option<String> =
		Arguments.get(1).filter(|Each| !Each.is_null()).map(|Each| {
			match Each {
				Value::String(Text) => Text.clone(),

				Other => Other.to_string(),
			}
		});

	// Fast path: return the cached response if it was built against the
	// current scan generation. Capture the generation BEFORE reading any
	// extension state: if the scanner merges + bumps while this call is
	// building, the stored pair carries the stale generation and the next
	// call rebuilds.
	let CacheSlot = CacheIndex::Fn(TypeFilter);

	let GenerationAtRead = ScanGeneration::Static.load(Ordering::SeqCst);

	if ProfileLocation.is_none() {
		match InstalledCache::Static[CacheSlot].lock().as_ref() {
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
			Duration::from_millis(ScanWaitCapMilliseconds::Const),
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
					ScanWaitCapMilliseconds::Const,
					Extensions.len()
				);
			},
		}
	}

	let Persisted =
		crate::ExtensionManagement::Enablement::Metadata::Record::All::Fn();

	// When a `profileLocation` names one profile whose `extensions.json`
	// manifest exists, user extensions come only from that profile's
	// membership; built-ins belong to every profile. An absent manifest keeps
	// the shared scan (the pre-membership default profile view).
	let ProfileManifest: Option<Vec<String>> = Arguments
		.get(1)
		.filter(|Each| !Each.is_null())
		.and_then(crate::ExtensionManagement::Profile::Location::Fn)
		.and_then(|Path| {
			let Identifiers =
				crate::ExtensionManagement::Profile::Members::Identifiers(
					&Path,
				);

			match Identifiers.is_empty() {
				true => None,

				false => Some(Identifiers),
			}
		});

	let Wrapped:Vec<Value> = Extensions
		.into_iter()
		.filter_map(|Manifest| {
			let IsBuiltin =
				M!(Manifest |> Key("isBuiltin") |> Flagged |> Or(true));

			let ExtensionType =
				if IsBuiltin { ExtensionTypeSystem::Const } else { ExtensionTypeUser::Const };

			match TypeFilter {
				Some(Wanted)

					if Wanted == ExtensionTypeSystem::Const
						|| Wanted == ExtensionTypeUser::Const =>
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

			// Per-profile membership: a user extension not listed in the
			// profile's manifest is not installed in that profile.
			if !IsBuiltin {
				if let Some(Listed) = ProfileManifest.as_ref() {
					if !Listed.iter().any(|Each| Each.eq_ignore_ascii_case(&ID)) {
						return None;
					}
				}
			}

			// Read the DTO location through the shared helper so a legacy
			// `{ path }`/`{ external }` object and the canonical `file://`
			// string both arrive as a decodable URL string.
			let RawLocation =
				crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationOf::Fn(
					&Manifest,
				)
				.and_then(
					crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationURI::Fn,
				)
				.map(Value::String);

			let Location = NormalizeURI(RawLocation.as_ref());

			let Size =
				crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationOf::Fn(
					&Manifest,
				)
				.and_then(
					crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationPath::Fn,
				)
				.map(|Path| Directory_Size::Fn(&Path))
				.unwrap_or(0);

			let mut Manifest = match Manifest {
				Value::Object(_) => Manifest,
				_ => json!({}),
			};

			match Manifest {
				Value::Object(ref mut Map) => {
					// `ILocalExtension.manifest` is an `IExtensionManifest`, which
					// has no `extensionLocation`; the envelope's `location` below
					// is the tagged URI the renderer revives. Leaving a string
					// copy inside the manifest lets VS Code's
					// `toExtensionDescription` (`...extension.manifest` spread
					// after `extensionLocation: extension.location`) replace the
					// revived URI with a string, so `getExtensionManagementServer`
					// reads `.scheme` as undefined and throws
					// `Invalid Extension file:///...`.
					Map.remove("extensionLocation");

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
				.and_then(|Each| {
					match Each {
						Value::Object(Fields) => Some(Fields),

						_ => None,
					}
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

			let IsApplicationScoped = Read_Bool("isApplicationScoped", false);

			let IsMachineScoped = Read_Bool("isMachineScoped", false);

			let IsWorkspaceScoped = Read_Bool("isWorkspaceScoped", false);

			let HasPreReleaseVersion = Read_Bool("hasPreReleaseVersion", false);

			let IsPreReleaseVersion = Read_Bool("isPreReleaseVersion", false)

				|| Manifest
					.get("version")
					.and_then(Value::as_str)
					.map(Hosted::ExtensionCompatibility::Version::Is_PreRelease::Fn)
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

			let PublisherID = Stored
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
					Manifest.get("installedTimestamp").and_then(Value::as_u64)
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
				"publisherId": PublisherID,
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
		*InstalledCache::Static[CacheSlot].lock() =
			Some((GenerationAtRead, Response.clone()));
	}

	Ok(Response)
}

use std::{
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::Duration,
};

use Common::{
	ExtensionManagement,
	ExtensionManagement::ContractExtensionManagement as _,
};
use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	VSCode::base::common::uri::URI::revive::Fn as NormalizeURI,
	dev_log,
};
use super::super::{
	Cache::CacheIndex,
	Contract::{
		ExtensionTypeSystem,
		ExtensionTypeUser,
		ScanWaitCapMilliseconds,
	},
	Size::Directory_Size,
	State::{InstalledCache, ScanGeneration},
};
