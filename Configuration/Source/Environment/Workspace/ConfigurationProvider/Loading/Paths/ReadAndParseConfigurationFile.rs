//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Paths::ReadAndParseConfigurationFile: reads and parses a single JSON configuration file, returning an empty object when the path is absent, unreadable or malformed

/// Reads and parses a single JSON configuration file, returning an empty
/// object when the path is absent, unreadable or malformed; successful parses
/// are cached for 250 ms.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	path: &Option<PathBuf>,
) -> Result<Value, Error_Common::ErrorCommon> {
	match path {
		Some(p) => {
			// Cache check: return a clone of the parsed value if the same
			// file was read within the TTL window.
			if let Ok(Cache) = SettingsFileCache().lock() {
				if let Some(Entry) = Cache.get(p) {
					if Hosted::Time::Now_Millis::Fn()
						.saturating_sub(Entry.StoredAt)
						< SettingsFileCacheTTLMilliseconds
					{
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
								Parsed: Parsed.clone(),
								StoredAt: Hosted::Time::Now_Millis::Fn(),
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
								Parsed: Value::Object(Map::new()),
								StoredAt: Hosted::Time::Now_Millis::Fn(),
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

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
use super::super::{
	Merge::NormalizeSettingsTree::Fn as NormalizeSettingsTree,
	State::{
		CachedSettingsValue::StateCachedSettingsValue as CachedSettingsValue,
		SettingsFileCache::Fn as SettingsFileCache,
		SettingsFileCacheTTLMilliseconds::Const as SettingsFileCacheTTLMilliseconds,
	},
};
