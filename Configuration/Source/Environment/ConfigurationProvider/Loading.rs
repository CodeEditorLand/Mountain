//! # Mountain::Environment::ConfigurationProvider::Loading: load and merge
//!
//! ## Contract
//!
//! - `ReadAndParseConfigurationFile(<Environment>, <Path>) -> Result<Value,
//!   Error_Common::Enum>`: reads and parses one settings file, caching the
//!   parsed value for 250 ms; missing, unreadable or malformed files yield an
//!   empty object.
//! - `Fn(<Environment>) -> Result<(), Error_Common::Enum>`: re-reads Default ->
//!   User -> Workspace and stores the merged object in `GlobalConfiguration`,
//!   merging one level of nested objects per top-level key.
//! - `CollectDefaultConfigurations(<ApplicationState>) -> Result<Value,
//!   Error_Common::Enum>`: collects extension `contributes.configuration`
//!   defaults in both object and array shapes.
//! - `ClearSettingsFileCache()`: drops every cached parse.
//! - `MUST` never propagate read or parse failures from
//!   `ReadAndParseConfigurationFile`; those return an empty object.
//!
//! ## Limits
//!
//! - The merge is not recursive: only one nested object level is merged per
//!   top-level key; deeper objects are replaced.
//! - `ReadAndParseConfigurationFile` and `CollectDefaultConfigurations` never
//!   return `Err`; their `Result` is always `Ok`.
//! - Cache entries are per path and expire after 250 ms.
//!
//! Cohesive mechanism: ClearSettingsFileCache, ReadAndParseConfigurationFile,
//! Fn, CollectDefaultConfigurations and InsertDottedDefault share the parse
//! cache and merge state.

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};

use serde_json::{Map, Value};

use tauri::Manager;

use crate::{
	ApplicationState::DTO::MergedConfigurationStateDTO::MergedConfigurationStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Short TTL cache for parsed `settings.json` reads: repeated reads within
/// `SettingsFileCacheTTLMilliseconds` reuse the parsed `Value`; 250 ms keeps
/// user edits visible within a quarter-second.
const SettingsFileCacheTTLMilliseconds:u64 = 250;

/// One cached parse and the instant it was stored.
struct CachedSettingsValue {

	/// When `Parsed` was read.
	StoredAt:Instant,

	/// Parsed JSON content of the settings file.
	Parsed:Value,
}

/// Returns the process-wide settings parse cache.
///
/// `bbtree::unsync::BBTreeMap` accepts only inline keys and panics on heap
/// keys (`PathBuf`), so the map lives behind a `std::sync::Mutex` (the same
/// class fixed in Grove/Cache/Air). The lock is never held across an `.await`.
fn SettingsFileCache() -> &'static Mutex<BBTreeMap<PathBuf, CachedSettingsValue>>
{

	static Cache:OnceLock<Mutex<BBTreeMap<PathBuf, CachedSettingsValue>>> =
		OnceLock::new();

	Cache.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Drops every cached `settings.json` parse. Caller: `UpdateValue` after
/// writing settings.
pub(crate) fn ClearSettingsFileCache() {

	if let Ok(mut Cache) = SettingsFileCache().lock() {
		Cache.clear();
	}
}

/// Reads and parses a single JSON configuration file, returning an empty
/// object when the path is absent, unreadable or malformed; successful parses
/// are cached for 250 ms.
pub(super) async fn ReadAndParseConfigurationFile(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	path:&Option<PathBuf>,
) -> Result<Value, Error_Common::Enum> {

	match path {
		Some(p) => {
			// Cache check: return a clone of the parsed value if the same
			// file was read within the TTL window.
			if let Ok(Cache) = SettingsFileCache().lock() {
				if let Some(Entry) = Cache.get(p) {
					if Entry.StoredAt.elapsed()

						< Duration::from_millis(
							SettingsFileCacheTTLMilliseconds,
						) {
						return Ok(Entry.Parsed.clone());
					}
				}
			}

			match Environment
				.ApplicationHandle
				.state::<Arc<ApplicationRunTime>>()
				.inner()
				.clone()
				.Run(ReadFile(p.clone()))
				.await
			{
				Ok(bytes) => {
					let Parsed = serde_json::from_slice(&bytes)
						.unwrap_or_else(|_| Value::Object(Map::new()));

					if let Ok(mut Cache) = SettingsFileCache().lock() {
						let _ = Cache.insert(
							p.clone(),

							CachedSettingsValue {
								Parsed:Parsed.clone(),
								StoredAt:Instant::now(),
							},
						);
					}

					return Ok(Parsed);
				},

				Err(_) => {},
			}
		},

		None => {},
	}

	Ok(Value::Object(Map::new()))
}

/// Loads and merges all configuration files into the effective configuration
/// stored in `ApplicationState`.
///
/// # Errors
///
/// Returns `Err` when configuration loading fails.
pub async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"config",

		"[ConfigurationProvider] Re-initializing and merging all \
		 configurations..."
	);

	let default_config =
		CollectDefaultConfigurations(&Environment.ApplicationState)?;

	let user_settings_path = Environment
		.ApplicationHandle
		.path()
		.app_config_dir()
		.map(|p| p.join("settings.json"))
		.ok();

	let workspace_settings_path = Environment
		.ApplicationState
		.Workspace
		.WorkSpaceConfigurationPath
		.lock()
		.clone();

	let user_config =
		ReadAndParseConfigurationFile(Environment, &user_settings_path).await?;

	let workspace_config =
		ReadAndParseConfigurationFile(Environment, &workspace_settings_path)
			.await?;

	// Merge order matches the cascade:
	// Default (base) -> User (overrides default) -> Workspace (overrides user)
	let mut merged = M!(default_config.as_object().cloned() |> Default);

	match user_config.as_object() {
		Some(user_map) => {
			for (key, value) in user_map {
				// Merge one level of nested objects; otherwise insert/replace.
				if value.is_object()

					&& merged.get(key.as_str()).is_some_and(|v| v.is_object())

				{
					match (
						value.as_object(),

						merged.get(key.as_str()).and_then(|v| v.as_object()),
					) {
						(Some(user_value), Some(_base_value)) => {
							for (inner_key, inner_value) in user_value {
								merged
									.get_mut(key.as_str())
									.and_then(|v| v.as_object_mut())
									.map(|m| {
										m.insert(
											inner_key.clone(),

											inner_value.clone(),
										);
									});
							}
						},

						_ => {},
					}
				} else {
					merged.insert(key.clone(), value.clone());
				}
			}
		},

		None => {},
	}

	match workspace_config.as_object() {
		Some(workspace_map) => {
			for (key, value) in workspace_map {
				if value.is_object()

					&& merged.get(key.as_str()).is_some_and(|v| v.is_object())

				{
					match (
						value.as_object(),

						merged.get(key.as_str()).and_then(|v| v.as_object()),
					) {
						(Some(workspace_value), Some(_base_value)) => {
							for (inner_key, inner_value) in workspace_value {
								merged
									.get_mut(key.as_str())
									.and_then(|v| v.as_object_mut())
									.map(|m| {
										m.insert(
											inner_key.clone(),

											inner_value.clone(),
										);
									});
							}
						},

						_ => {},
					}
				} else {
					merged.insert(key.clone(), value.clone());
				}
			}
		},

		None => {},
	}

	let configuration_size = merged.len();

	let final_config =
		MergedConfigurationStateDTO::Create(Value::Object(merged));

	*Environment.ApplicationState.Configuration.GlobalConfiguration.lock() =
		final_config.Data;

	dev_log!(
		"config",

		"[ConfigurationProvider] Configuration merged successfully with {} \
		 top-level keys.",
		configuration_size
	);

	Ok(())
}

/// Collects default configurations from all installed extensions.
///
/// Reads each extension's `contributes.configuration` entry and pulls the
/// `default` value out of every property declaration. Stock VS Code extensions
/// (vscode.git, vscode.npm, gitlens, etc.) declare their settings via the
/// `properties` map shape:
///
/// ```jsonc
/// "contributes": {
///   "configuration": {
///     "title": "Git",
///     "properties": {
///       "git.enabled":                 { "type": "boolean", "default": true,  "description": "..." },
///       "git.path":                    { "type": ["string","array"], "default": null, "description": "..." },
///       "git.autoRepositoryDetection": { "type": ["boolean","string"], "default": true, "description": "..." }
///     }
///   }
/// }
/// ```
///
/// `contributes.configuration` accepts both a single object and an array of
/// objects (older multi-section schema), so both shapes are walked and
/// `properties` is read from each block. Dotted keys (`git.enabled`) are split
/// into a nested map shape so callers using `InspectConfigurationValue`'s
/// `path.split('.').try_fold(...)` land on the right node.
pub(super) fn CollectDefaultConfigurations(
	application_state:&crate::ApplicationState::State::ApplicationState::ApplicationState,
) -> Result<Value, Error_Common::Enum> {

	let mut default_config = Map::new();

	let Extensions:std::collections::HashMap<String, crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO> = application_state
		.Extension
		.ScannedExtensions
		.ScannedExtensions
		.range_cloned::<String, _>(..)
		.collect();

	for Extension in Extensions.values() {
		let contributes = M!(Let_Some(&Extension.Contributes, contributes, {
			continue;
		}));

		let configuration = M!(Let_Some(
			M!(contributes |> Key("configuration")),

			configuration,

			{
				continue;
			}
		));

		// Walk EITHER an array of {properties} blocks OR a single one.
		let blocks:Vec<&Value> = match M!(configuration |> Arrayed) {
			Some(array) => array.iter().collect(),

			None => {
				vec![configuration]
			},
		};

		for block in blocks {
			let properties = M!(Let_Some(
				M!(block |> Key("properties") |> Objected),

				properties,

				{
					continue;
				}
			));

			for (DottedKey, Schema) in properties {
				InsertDottedDefault(
					&mut default_config,

					DottedKey,

					M!(Let_Some(M!(Schema |> Key("default")), default, {
						continue;
					}))
					.clone(),
				);
			}
		}
	}

	Ok(Value::Object(default_config))
}

/// Insert a value into `target` at the dotted path `git.enabled`,
/// creating intermediate object nodes as needed. Mirrors
/// `InspectConfigurationValue`'s `try_fold` traversal so a lookup
/// for `git.enabled` finds `target["git"]["enabled"]`.
fn InsertDottedDefault(
	Target:&mut Map<String, Value>,

	dotted:&str,

	value:Value,
) {

	let parts:Vec<&str> = dotted.split('.').collect();

	if parts.is_empty() {
		return;
	}

	if parts.len() == 1 {
		Target.insert(parts[0].to_string(), value);

		return;
	}

	let head = parts[0];

	let entry = Target
		.entry(head.to_string())
		.or_insert_with(|| Value::Object(Map::new()));

	if !entry.is_object() {
		// Conflicting prior insert (e.g. another extension declared
		// `git` as a non-object). Replace with a fresh map so we don't
		// silently drop the deeper key. Last-writer-wins matches the
		// merge precedence in `Loading::Fn`.
		*entry = Value::Object(Map::new());
	}

	match entry.as_object_mut() {
		Some(child) => {
			// Walk the rest of the dotted path recursively. Re-build a
			// `Map<String, Value>` and insert from there, then move it
			// back. (Borrow-checker-friendly variant of in-place
			// recursion.)
			let mut sub = std::mem::take(child);

			InsertDottedDefault(&mut sub, &parts[1..].join("."), value);

			*child = sub;
		},

		None => {},
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Settings_File_Cache_Accepts_Heap_Keys() {
		ClearSettingsFileCache();

		let Key = PathBuf::from("/tmp/land-settings-cache-test.json");

		{
			let mut Cache = SettingsFileCache().lock().expect("cache lock");

			let _ = Cache.insert(
				Key.clone(),

				CachedSettingsValue {
					Parsed:Value::String("value".to_string()),
					StoredAt:Instant::now(),
				},
			);

			assert_eq!(
				Cache.get(&Key).map(|Entry| Entry.Parsed.clone()),

				Some(Value::String("value".to_string()))
			);
		}

		ClearSettingsFileCache();

		assert!(
			SettingsFileCache().lock().expect("cache lock").is_empty(),

			"ClearSettingsFileCache must empty the heap-keyed map"
		);
	}
}
