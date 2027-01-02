//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache: extension manifest cache loader
//!
//! ## Contract
//!
//! - `Fn(<BinaryDir>, <ScanPaths>) -> Result<Option<BBTreeMap<String,
//!   ExtensionDescriptionStateDTO>>, Error_Common::Enum>`: loads
//!   `extensions.manifest.json` from `BinaryDir` or `BinaryDir/../Resources`
//!   and hydrates the DTOs into a map keyed by extension id. Each row's
//!   `normalized` value is the `Land.ExtensionManifest/1` typed row owned by
//!   `Hosted::ExtensionManifest`; no raw `package.json` manifest is rehydrated
//!   for a current cache.
//! - `MUST` skip the 24-hour staleness check for bundled caches and resolve
//!   built-in paths under `ScanPaths`.
//! - `MUST` migrate a legacy cache row that has no `normalized` value by
//!   parsing its raw `manifest` once through
//!   `Hosted::ExtensionManifest::Parse::Fn` (never by deserialising raw
//!   `package.json` straight into the DTO), so old caches remain readable while
//!   new rows stay normalized-only.
//! - `MUST` skip a row whose `normalized.schema` is not
//!   `Land.ExtensionManifest/1` unless it also carries a legacy raw manifest to
//!   migrate, and skip a row that has neither boundary value.
//! - `MUST` skip cached test-only built-in directories while the `Test` switch
//!   is off, matching the live scanner's shipped inventory policy.
//! - `MUST` skip cached non-builtin entries whose recorded absolute path is not
//!   inside any current `ScanPaths` root: the pre-baked manifest also records
//!   the build machine's user roots, and those must not leak into a launch
//!   whose scan roots exclude them (for example a `Lodge` / `--extensions-dir`
//!   isolated profile).
//! - `MUST` carry the manifest's `enabledApiProposals` array onto every
//!   hydrated description (an empty array when the manifest omits it or
//!   declares `[]`) so the extension host's proposed-API gate receives the same
//!   declarations the packaged `package.json` advertises.
//! - `MUST` hydrate installation metadata that the cache blob does not store
//!   (`TargetPlatform`, `PreRelease`, `Pinned`, the scope flags,
//!   `HasPreReleaseVersion`, `InstalledTimestamp`, `Source`, `PublisherID`,
//!   `UUID`, `Validations`) with neutral defaults (`None` / `false`).
//! - `MUST` project every manifest-derived field through
//!   `ExtensionDescriptionStateDTO::ProjectManifest` from the one shared
//!   `Hosted::ExtensionManifest` snapshot, never by deserialising a raw
//!   manifest value straight into the DTO.
//! - Refuses a missing, stale, unreadable, unparseable, wrong-version or empty
//!   cache as `Ok(None)` so the caller falls back to the live scan (mechanism:
//!   `Result` / `match`).
//! - Refuses a failed freshness stat with `Err(Error_Common::Enum::Unknown)`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only version 1 of the cache blob is accepted; the row-level
//!   `normalized.schema` distinguishes normalized rows from legacy raw rows.
//! - Built-in detection also treats any path whose parent directory is named
//!   `extensions` as built-in.
//!
//! Implementation detail: `CachedEntry` and `CacheBlob` are private serde
//! schemas used only by `Fn`.

/// Tries to load extension descriptors from the pre-baked manifest cache.
///
/// Probes `BinaryDir/extensions.manifest.json` (dev binary next to the repo
/// cache) and then `BinaryDir/../Resources/extensions.manifest.json` (the
/// `.app` bundle path). Bundled caches skip the staleness check because they
/// were written at build time with the packed extensions.
///
/// # Errors
///
/// Returns `Err(Error_Common::Enum::Unknown)` when the freshness stat of a
/// non-bundled cache fails. A missing, stale, unreadable, unparseable,
/// wrong-version or empty cache returns `Ok(None)` instead.
pub async fn Fn(
	BinaryDir: &PathBuf,

	ScanPaths: &[PathBuf],
) -> Result<
	Option<BBTreeMap<String, ExtensionDescriptionStateDTO>>,
	Error_Common::ErrorCommon,
> {
	// Probe 1: alongside the binary (dev / repo run).
	let DevCachePath = BinaryDir.join("extensions.manifest.json");

	// Probe 2: inside .app bundle at Contents/Resources/ (bundle run).
	let BundleCachePath = BinaryDir
		.join(crate::ResourcePath::Resource_Root)
		.join(crate::ResourcePath::Tauri::Extensions_Manifest);

	// Pick the first probe that exists, noting whether it is the bundled copy.
	let (CachePath, IsBundled) =
		if tokio::fs::metadata(&DevCachePath).await.is_ok() {
			(DevCachePath, false)
		} else if tokio::fs::metadata(&BundleCachePath).await.is_ok() {
			(BundleCachePath, true)
		} else {
			dev_log!(
				"extensions",
				"[ExtensionCache] Cache not found at {}",
				DevCachePath.display()
			);

			return Ok(None);
		};

	// --- Freshness check (skipped for bundled caches - built with the app) ---
	let Age = if IsBundled {
		Duration::ZERO
	} else {
		tokio::fs::metadata(&CachePath)
			.await
			.map_err(|_| {
				Error_Common::ErrorCommon::Unknown {
					Description: "cache stat failed".into(),
				}
			})?
			.modified()
			.ok()
			.and_then(|T| T.elapsed().ok())
			.unwrap_or(Duration::MAX)
	};

	if !IsBundled && Age > MaxCacheAge {
		dev_log!(
			"extensions",
			"[ExtensionCache] Cache is stale ({:.0}s > {:.0}s), falling back \
			 to live scan",
			Age.as_secs_f32(),
			MaxCacheAge.as_secs_f32()
		);

		return Ok(None);
	}

	// --- Read + parse ---
	let Bytes = M!(Take_Ok(tokio::fs::read(&CachePath).await, B, E, {
		dev_log!(
			"extensions",
			"warn: [ExtensionCache] Read failed: {}; falling back to live scan",
			E
		);

		return Ok(None);
	}));

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Text) => Text,

		Err(Error) => {
			dev_log!(
				"extensions",
				"warn: [ExtensionCache] Parse error: {}; falling back to live scan",
				Error
			);

			return Ok(None);
		},
	};

	let Limit = Hosted::Boundary::Limit::Default();

	let Blob:CacheBlob::LoadFromCacheCacheBlob = match Hosted::Boundary::Decode::Fn(Text, &Limit) {
		Ok(Value) => match <CacheBlob::LoadFromCacheCacheBlob as serde::Deserialize>::deserialize(Value) {
			Ok(Blob) => Blob,

			Err(Error) => {
				dev_log!(
					"extensions",

					"warn: [ExtensionCache] Parse error: {}; falling back to live scan",

					Error
				);

				return Ok(None);
			},
		},

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: [ExtensionCache] Parse error: {}; falling back to live scan",

				Error.Message
			);

			return Ok(None);
		},
	};

	if Blob.version != 1 {
		dev_log!(
			"extensions",
			"[ExtensionCache] Unsupported cache version {}; falling back to \
			 live scan",
			Blob.version
		);

		return Ok(None);
	}

	// An empty extension list means the cache was written as a stub before a
	// real manifest bake. Treat it as a cache miss so the live scan produces
	// the actual extension list.
	if Blob.extensions.is_empty() {
		dev_log!(
			"extensions",
			"[ExtensionCache] Empty cache (count=0), falling back to live scan"
		);

		return Ok(None);
	}

	// --- Hydrate into ExtensionDescriptionStateDTO ---
	let mut Map: BBTreeMap<String, ExtensionDescriptionStateDTO> =
		BBTreeMap::with_capacity(Blob.extensions.len());

	// Built-in entries record `extensions/<dir>`. The real extension root is
	// whatever `ScanPathConfigure` resolved for this run, so the directory name
	// is looked up under those roots instead of a hardcoded bundle layout.
	let Resolve = |Builtin: bool, Recorded: &str| -> String {
		let RecordedPath = PathBuf::from(Recorded);

		match Builtin || !RecordedPath.is_absolute() {
			false => Recorded.to_string(),

			true => {
				let Name = match RecordedPath.file_name() {
					Some(Each) => Each.to_os_string(),

					None => return Recorded.to_string(),
				};

				for Root in ScanPaths {
					let Resolved = Root.join(&Name);

					if Resolved.exists() {
						return M!(Hosted::File::Reads::Canonical::Fn(&Resolved) |> Lossy);
					}
				}

				Recorded.to_string()
			},
		}
	};

	let mut SkippedUserEntries = 0usize;

	let mut SkippedTestOnlyEntries = 0usize;

	let mut SkippedInvalidRows = 0usize;

	let IncludeTestExtensions =
		crate::ExtensionManagement::Scanner::Scan::Policy::IncludeTestExtensions::Fn();

	for Entry in Blob.extensions {
		// The manifest is baked at build time and includes the build machine's
		// user roots as non-builtin rows with absolute paths. Hydrate such a
		// row only when this launch's resolved scan roots actually contain
		// it; otherwise a custom `Lodge`/`--extensions-dir` (which excludes
		// the default profile root) would still see the default user
		// extensions through the cache and Cocoon init data.
		if !Entry.builtin
			&& Path::new(&Entry.path).is_absolute()
			&& !IsWithinScanRoot(Path::new(&Entry.path), ScanPaths)
		{
			SkippedUserEntries += 1;

			continue;
		}

		let Path = Resolve(Entry.builtin, &Entry.path);

		let Path = &Path;

		let ExtID = Entry.id.clone();

		let Directory = PathBuf::from(&Entry.path)
			.file_name()
			.and_then(|Each| Each.to_str())
			.unwrap_or(&ExtID)
			.to_string();

		if !IncludeTestExtensions
			&& Hosted::ExtensionManifest::Inventory::IsTestOnlyExtension::Fn(
				&Directory,
				Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const,
			) {
			SkippedTestOnlyEntries += 1;

			continue;
		}

		// Current cache rows carry only the normalized typed boundary. A legacy
		// row from a cache written before that boundary existed is migrated
		// once through the shared owner; a foreign schema is not trusted.
		let Parsed = match Entry.normalized.as_ref() {
			Some(Row)
				if Row.get("schema").and_then(Value::as_str)
					== Some(Hosted::ExtensionManifest::Schema::Const) =>
			{
				match Hosted::ExtensionManifest::Projection::ParseNormalized::Fn(
					Row,
				) {
					Some(Parsed) => Parsed,

					None => {
						SkippedInvalidRows += 1;

						dev_log!(
							"extensions",
							"warn: [ExtensionCache] Skipped row '{}' with an \
							 invalid normalized manifest",
							ExtID
						);

						continue;
					},
				}
			},

			_ => {
				match Entry.manifest.as_ref() {
					Some(Legacy) => {
						Hosted::ExtensionManifest::Parse::Fn(&Directory, Legacy)
					},

					None => {
						SkippedInvalidRows += 1;

						dev_log!(
							"extensions",
							"warn: [ExtensionCache] Skipped row '{}' without a \
						 Land.ExtensionManifest/1 normalized row or legacy \
						 manifest",
							ExtID
						);

						continue;
					},
				}
			},
		};

		// Built-in when the manifest says so, or for a legacy cache row whose
		// relative path has the built-in `extensions/<dir>` shape. An absolute
		// recorded path is a user-root row: it also sits under a directory
		// named `extensions` (`~/.fiddee/extensions/<dir>`), so the parent-name
		// heuristic must not reclassify it as built-in.
		let RecordedPath = PathBuf::from(&Entry.path);

		let IsBuiltin = Entry.builtin
			|| (!RecordedPath.is_absolute()
				&& RecordedPath
					.parent()
					.and_then(|P| P.file_name())
					.and_then(|N| N.to_str())
					.map(|N| N == "extensions")
					.unwrap_or(false));

		// Identity, entries, normalized activation events, contribution rows
		// and every manifest metadata field come from the one shared
		// parser/normalizer; discovery metadata stays at its neutral default.
		let mut DTO: ExtensionDescriptionStateDTO =
			ExtensionDescriptionStateDTO::ProjectManifest(&Parsed);

		DTO.Identifier = serde_json::json!({ "value": ExtID });

		// file:// URI string - revive.rs parses it via parse::Fn into
		// the {scheme, authority, path, ...} URI payload shape (which
		// percent-decodes the path). `URL::from_file_path` also strips the
		// Windows `\\?\` verbatim prefix that `canonicalize()` returns, so
		// the URL is `file:///C:/...` rather than `file://///?/C:/...`.
		DTO.ExtensionLocation = Value::String(
			crate::VSCode::base::common::uri::URI::file::URL::Fn(
				std::path::Path::new(Path),
			),
		);

		DTO.IsBuiltin = IsBuiltin;

		Map.insert(ExtID, DTO);
	}

	if SkippedUserEntries > 0 {
		dev_log!(
			"extensions",
			"[ExtensionCache] Skipped {} cached non-builtin extension(s) \
			 outside the configured scan paths",
			SkippedUserEntries
		);
	}

	if SkippedTestOnlyEntries > 0 {
		dev_log!(
			"extensions",
			"[ExtensionCache] Skipped {} cached test-only extension(s) while \
			 the Test switch is off",
			SkippedTestOnlyEntries
		);
	}

	if SkippedInvalidRows > 0 {
		dev_log!(
			"extensions",
			"[ExtensionCache] Skipped {} cache row(s) without a valid \
			 Land.ExtensionManifest/1 boundary or legacy manifest",
			SkippedInvalidRows
		);
	}

	dev_log!(
		"extensions",
		"[ExtensionCache] Loaded {} extensions from {} cache ({} bytes{})",
		Map.len(),
		if IsBundled { "bundled" } else { "dev" },
		Bytes.len(),
		if IsBundled {
			String::new()
		} else {
			format!(", {:.0}s old", Age.as_secs_f32())
		}
	);

	Ok(Some(Map))
}

/// Returns true when `Candidate` is a child of one of the configured scan
/// roots. Both sides go through `Hosted::File::Reads::Canonical`, which resolves
/// existing paths and simplifies a safe Windows verbatim prefix so slash styles
/// and verbatim prefixes compare consistently.
fn IsWithinScanRoot(Candidate: &Path, ScanPaths: &[PathBuf]) -> bool {
	let ResolvedCandidate = Hosted::File::Reads::Canonical::Fn(Candidate);

	ScanPaths.iter().any(|Root| {
		let ResolvedRoot = Hosted::File::Reads::Canonical::Fn(Root);

		ResolvedCandidate.starts_with(&ResolvedRoot)
			&& ResolvedCandidate != ResolvedRoot
	})
}

mod CachedEntry;

mod CacheBlob;

mod MaxCacheAge;

#[cfg(test)]
mod Test;

use std::{
	path::{Path, PathBuf},
	time::Duration,
};

use Common::Error::Common as Error_Common;
use serde::Deserialize;
use serde_json::Value;
use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		Internal::ExtensionScanner::LoadFromCache::MaxCacheAge::Const as MaxCacheAge,
	},
	dev_log,
};
