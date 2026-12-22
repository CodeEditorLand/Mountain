//! # LibraryMountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache: extension manifest cache loader
//!
//! ## Contract
//!
//! - `Fn(<BinaryDir>, <ScanPaths>) -> Result<Option<HashMap<String,
//!   ExtensionDescriptionStateDTO>>, Error_Common::Enum>`: loads
//!   `extensions.manifest.json` from `BinaryDir` or `BinaryDir/../Resources`
//!   and hydrates the DTOs into a map keyed by extension id.
//! - `MUST` skip the 24-hour staleness check for bundled caches and resolve
//!   built-in paths under `ScanPaths`.
//! - `MUST` hydrate installation metadata that the cache blob does not store
//!   (`TargetPlatform`, `PreRelease`, `Pinned`, the scope flags,
//!   `HasPreReleaseVersion`, `InstalledTimestamp`, `Source`, `PublisherId`,
//!   `UUID`, `Validations`) with neutral defaults (`None` / `false`).
//! - Refuses a missing, stale, unreadable, unparseable, wrong-version or empty
//!   cache as `Ok(None)` so the caller falls back to the live scan (mechanism:
//!   `Result` / `match`).
//! - Refuses a failed freshness stat with `Err(Error_Common::Enum::Unknown)`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only version 1 of the cache format is accepted.
//! - Built-in detection also treats any path whose parent directory is named
//!   `extensions` as built-in.
//!
//! Implementation detail: `CachedEntry` and `CacheBlob` are private serde
//! schemas used only by `Fn`.

use std::{collections::HashMap, path::PathBuf, time::Duration};

use Common::Error::Common as Error_Common;
use serde::Deserialize;
use serde_json::Value;

use crate::{
	ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
	dev_log,
};

/// One entry in the pre-baked cache file.
#[derive(Debug, Deserialize)]
struct CachedEntry {
	/// Extension identifier used as the map key.
	id:String,

	/// Recorded extension path; built-ins are resolved under `ScanPaths`.
	path:String,

	/// True when the entry came from the placed built-in tree; its `path` is
	/// then relative to the extensions root and resolved at load time.
	#[serde(default)]
	builtin:bool,

	/// Raw `package.json` manifest value.
	manifest:Value,
}

/// Top-level cache blob.
#[derive(Debug, Deserialize)]
struct CacheBlob {
	/// Cache format version; only `1` is accepted.
	version:u32,

	/// Number of entries recorded when the cache was written.
	count:u32,

	/// Cached extension entries.
	extensions:Vec<CachedEntry>,
}

/// Maximum cache age for dev/repo runs (binary sits next to the cache file).
/// 24 hours: extensions don't change between builds; the build always
/// regenerates the cache, so 10 min was too tight for normal dev workflows.
const MaxCacheAge:Duration = Duration::from_secs(86_400);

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
	BinaryDir:&PathBuf,

	ScanPaths:&[PathBuf],
) -> Result<
	Option<HashMap<String, ExtensionDescriptionStateDTO>>,
	Error_Common::Enum,
> {
	// Probe 1: alongside the binary (dev / repo run).
	let DevCachePath = BinaryDir.join("extensions.manifest.json");

	// Probe 2: inside .app bundle at Contents/Resources/ (bundle run).
	let BundleCachePath =
		BinaryDir.join("../Resources/extensions.manifest.json");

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
				Error_Common::Enum::Unknown {
					Description:"cache stat failed".into(),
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

	let Blob:CacheBlob = M!(Take_Ok(serde_json::from_slice(&Bytes), B, E, {
		dev_log!(
			"extensions",
			"warn: [ExtensionCache] Parse error: {}; falling back to live scan",
			E
		);

		return Ok(None);
	}));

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
	let mut Map:HashMap<String, ExtensionDescriptionStateDTO> =
		HashMap::with_capacity(Blob.extensions.len());

	// Built-in entries record `extensions/<dir>`. The real extension root is
	// whatever `ScanPathConfigure` resolved for this run, so the directory name
	// is looked up under those roots instead of a hardcoded bundle layout.
	let Resolve = |Builtin:bool, Recorded:&str| -> String {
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
						return M!(Resolved.canonicalize().unwrap_or(Resolved) |> Lossy);
					}
				}

				Recorded.to_string()
			},
		}
	};

	for Entry in Blob.extensions {
		let Manifest = &Entry.manifest;

		let Path = Resolve(Entry.builtin, &Entry.path);

		let Path = &Path;

		// Helpers scoped to each manifest to eliminate repeated extraction
		// chains.
		let str =
			|k:&str| M!(Manifest |> Key(k) |> Texted |> Map(str::to_string));

		let str_or = |k:&str, d:&str| {
			M!(Manifest |> Key(k) |> Texted |> Or(d)).to_string()
		};

		let arr = |k:&str| -> Option<Vec<String>> {
			M!(Manifest
				|> Key(k)
				|> Clone
				|> Map(|V| serde_json::from_value(V).ok())
				|> Default)
		};

		let ExtID = Entry.id.clone();

		let Publisher = M!(Manifest
			|> Key("publisher")
			|> Texted
			|> Or(Entry.id.split('.').next().unwrap_or("unknown")))
		.to_string();

		// Built-in when the manifest says so, or when the parent directory is
		// named "extensions" (the live-scan shape).
		let IsBuiltin = Entry.builtin
			|| PathBuf::from(Path)
				.parent()
				.and_then(|P| P.file_name())
				.and_then(|N| N.to_str())
				.map(|N| N == "extensions")
				.unwrap_or(false);

		let Dto = ExtensionDescriptionStateDTO {
			ActivationEvents:arr("activationEvents"),

			AiKey:str("aiKey"),

			Browser:str("browser"),

			Bugs:M!(Manifest |> Key("bugs") |> Clone),

			Capabilities:M!(Manifest |> Key("capabilities") |> Clone),

			Categories:arr("categories"),

			Contributes:M!(Manifest |> Key("contributes") |> Clone),

			Description:str("description"),

			DisplayName:str("displayName"),

			Engines:M!(Manifest
				|> Key("engines")
				|> Clone
				|> Or(serde_json::json!({}))),

			ExtensionDependencies:arr("extensionDependencies"),

			ExtensionKind:M!(Manifest |> Key("extensionKind") |> Clone),

			// file:// URI string - Normalize.rs parses it via FromURL::Fn into
			// the {scheme, authority, path, ...} URIComponents shape (which
			// percent-decodes the path). `Url::from_file_path` also strips the
			// Windows `\\?\` verbatim prefix that `canonicalize()` returns, so
			// the URL is `file:///C:/...` rather than `file://///?/C:/...`.
			ExtensionLocation:Value::String(
				crate::IPC::URIComponents::FromFilePath::URL(
					std::path::Path::new(Path),
				),
			),

			ExtensionPack:arr("extensionPack"),

			HasPreReleaseVersion:false,

			Homepage:str("homepage"),

			Icon:str("icon"),

			Identifier:serde_json::json!({ "value": ExtID }),

			InstalledTimestamp:None,

			IsApplicationScoped:false,

			IsBuiltin,

			IsMachineScoped:false,

			IsUnderDevelopment:false,

			IsWorkspaceScoped:false,

			Keywords:arr("keywords"),

			License:str("license"),

			Main:str("main"),

			ModuleType:str("type"),

			Name:str_or("name", ""),

			Pinned:false,

			PreRelease:false,

			Publisher,

			PublisherId:None,

			Repository:M!(Manifest |> Key("repository") |> Clone),

			Source:None,

			TargetPlatform:None,

			UUID:None,

			Validations:None,

			Version:str_or("version", "0.0.0"),
		};

		Map.insert(ExtID, Dto);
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
