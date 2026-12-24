//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::ReadAndParseConfigurationFile: leaf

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
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::State::SettingsFileCacheTTLMilliseconds::Const as SettingsFileCacheTTLMilliseconds;
use super::super::State::CachedSettingsValue::Struct as CachedSettingsValue;
use super::super::State::SettingsFileCache::Fn as SettingsFileCache;
use super::super::Merge::NormalizeSettingsTree::Fn as NormalizeSettingsTree;
use super::super::Load::Fn::Fn as Fn;
/// Reads and parses a single JSON configuration file, returning an empty
/// object when the path is absent, unreadable or malformed; successful parses
/// are cached for 250 ms.
pub(in crate::Environment::Workspace::ConfigurationProvider) async fn Fn(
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
					let Parsed = serde_json::from_slice::<Value>(&bytes)
						.map(|ParsedValue| {
							match ParsedValue.as_object() {
								Some(Object) => {
									Value::Object(NormalizeSettingsTree(Object))
								},

								None => Value::Object(Map::new()),
							}
						})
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

				Err(_) => {
					// Negative-cache the missing/unreadable file for the same
					// TTL: folder overlays run on every read and must not probe
					// disk each time. `ClearSettingsFileCache` after writes and
					// the 250 ms expiry keep newly created files visible.
					if let Ok(mut Cache) = SettingsFileCache().lock() {
						let _ = Cache.insert(
							p.clone(),
							CachedSettingsValue {
								Parsed:Value::Object(Map::new()),
								StoredAt:Instant::now(),
							},
						);
					}
				},
			}
		},

		None => {},
	}

	Ok(Value::Object(Map::new()))
}
