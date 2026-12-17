//! # Mountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache
//!
//! ## What this is
//!
//! Loads the pre-baked extension manifest cache (`extensions.manifest.json`,
//! version 1) from beside the binary or `../Resources/`, hydrating
//! `ExtensionDescriptionStateDTO`s in one read; bundled caches skip the
//! staleness check (dev limit 24 h) and built-ins are detected by an
//! `extensions` parent directory.
//!
//! ## What it refuses
//!
//! - Missing, stale, unreadable, unparseable, wrong-version or empty caches:
//!   `Ok(None)` so the caller falls back to the live scan; only a stat error
//!   surfaces `Unknown`.

use std::{collections::HashMap, path::PathBuf, time::Duration};

use CommonLibrary::Error::Common;
use serde::Deserialize;
use serde_json::Value;

use crate::{
	ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
	dev_log,
};

/// One entry in the pre-baked cache file.
#[derive(Debug, Deserialize)]
struct CachedEntry {
	id:String,

	path:String,

	/// True when the entry came from the placed built-in tree; its `path` is
	/// then relative to the extensions root and resolved at load time.
	#[serde(default)]
	builtin:bool,

	manifest:Value,
}

/// Top-level cache blob.
#[derive(Debug, Deserialize)]
struct CacheBlob {
	version:u32,

	count:u32,

	extensions:Vec<CachedEntry>,
}

/// Maximum cache age for dev/repo runs (binary sits next to the cache file).
/// 24 hours: extensions don't change between builds; the build always
/// regenerates the cache, so 10 min was too tight for normal dev workflows.
const MaxCacheAge:Duration = Duration::from_secs(86_400);

/// Try to load extension descriptors from the pre-baked manifest cache.
/// Probes two locations in order:
///   1. `BinaryDir/extensions.manifest.json` - dev binary next to repo cache
///   2. `BinaryDir/../Resources/extensions.manifest.json` - .app bundle path
///      (tauri.conf.json copies Sky/Target/extensions.manifest.json there)
/// Bundled caches skip the stale check: they were written at build time and
/// are always consistent with the extensions packed into the same .app.
/// Returns `Ok(Some(map))` on a cache hit, `Ok(None)` when the cache is
/// missing/stale/incompatible, and `Err(_)` only on unexpected I/O errors.
pub async fn Fn(
	BinaryDir:&PathBuf,

	ScanPaths:&[PathBuf],
) -> Result<Option<HashMap<String, ExtensionDescriptionStateDTO>>, Common::Enum>
{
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
		let Metadata = tokio::fs::metadata(&CachePath).await.map_err(|_| {
			Common::Enum::Unknown { Description:"cache stat failed".into() }
		})?;

		Metadata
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
	let Bytes = match tokio::fs::read(&CachePath).await {
		Ok(B) => B,

		Err(E) => {
			dev_log!(
				"extensions",
				"warn: [ExtensionCache] Read failed: {}; falling back to live \
				 scan",
				E
			);

			return Ok(None);
		},
	};

	let Blob:CacheBlob = match serde_json::from_slice(&Bytes) {
		Ok(B) => B,

		Err(E) => {
			dev_log!(
				"extensions",
				"warn: [ExtensionCache] Parse error: {}; falling back to live \
				 scan",
				E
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

	// An empty extension list means the cache was written as a stub (e.g.
	// by build.rs before a real BakeExtensionManifest run). Treat it as a
	// cache miss so the live scan produces the actual extension list.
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
						return Resolved
							.canonicalize()
							.unwrap_or(Resolved)
							.to_string_lossy()
							.to_string();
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
			Identifier:serde_json::json!({ "value": ExtID }),

			Name:str_or("name", ""),

			Version:str_or("version", "0.0.0"),

			Publisher,

			Engines:M!(Manifest
				|> Key("engines")
				|> Clone
				|> Or(serde_json::json!({}))),

			Main:str("main"),

			Browser:str("browser"),

			ModuleType:str("type"),

			IsBuiltin,

			IsUnderDevelopment:false,

			// file:// URI string - Normalize.rs parses it via FromURL::Fn into
			// the {scheme, authority, path, ...} URIComponents shape.
			ExtensionLocation:Value::String(format!("file://{}", Path)),

			ActivationEvents:arr("activationEvents"),

			Contributes:M!(Manifest |> Key("contributes") |> Clone),

			Categories:arr("categories"),

			DisplayName:str("displayName"),

			Description:str("description"),

			Keywords:arr("keywords"),

			Repository:M!(Manifest |> Key("repository") |> Clone),

			Bugs:M!(Manifest |> Key("bugs") |> Clone),

			Homepage:str("homepage"),

			License:str("license"),

			Icon:str("icon"),

			AiKey:str("aiKey"),

			ExtensionKind:M!(Manifest |> Key("extensionKind") |> Clone),

			Capabilities:M!(Manifest |> Key("capabilities") |> Clone),

			ExtensionDependencies:arr("extensionDependencies"),

			ExtensionPack:arr("extensionPack"),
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
