//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Load::Fn: leaf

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

	let workspace_settings_path =
		Environment.ApplicationState.Workspace.GetConfigurationPath().clone();

	let user_config =
		ReadAndParseConfigurationFile(Environment, &user_settings_path).await?;

	let workspace_config =
		ReadAndParseConfigurationFile(Environment, &workspace_settings_path)
			.await?;

	// Merge order matches the cascade:
	// Default (base) -> User -> Workspace -> single-folder WorkspaceFolder.
	let mut merged = match default_config.as_object() {
		Some(Object) => NormalizeSettingsTree(Object),

		None => Map::new(),
	};

	if let Some(user_map) = user_config.as_object() {
		MergeSettingsTrees(&mut merged, user_map);
	}

	if let Some(workspace_map) = workspace_config.as_object() {
		MergeSettingsTrees(&mut merged, workspace_map);
	}

	// Per-folder `.vscode/settings.json` layers (workspaceFolder scope). In a
	// single-folder workspace that file is the workspace settings file
	// (vanilla semantics), so it merges into the global base here. In a
	// multi-root workspace folder settings are resource-scoped and are applied
	// per read by `LoadFolderLayerForRead`, never globally.
	let mut Folders =
		Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

	Folders.sort_by_key(|Folder| Folder.Index);

	if Folders.len() == 1 {
		if let Some(Folder) = Folders.first() {
			let SettingsPath = FolderSettingsPath(Folder);

			let FolderConfig =
				ReadAndParseConfigurationFile(Environment, &SettingsPath)
					.await?;

			if let Some(FolderMap) = FolderConfig.as_object() {
				MergeSettingsTrees(&mut merged, FolderMap);
			}
		}
	}

	// The in-memory `Memory` target layer sits on top of every disk scope so
	// a memory override survives a later disk write that triggers this
	// re-merge. It is stored separately from the merged tree and re-applied on
	// every `Fn` and read.
	let MemoryConfig =
		Environment.ApplicationState.Configuration.GetMemoryConfiguration();

	if let Some(MemoryMap) = MemoryConfig.as_object() {
		let NormalizedMemory = NormalizeSettingsTree(MemoryMap);

		MergeSettingsTrees(&mut merged, &NormalizedMemory);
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

use super::super::Merge::NormalizeSettingsTree::Fn as NormalizeSettingsTree;
use super::super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees;
use super::super::Paths::FolderSettingsPath::Fn as FolderSettingsPath;
use super::super::Paths::ReadAndParseConfigurationFile::Fn as ReadAndParseConfigurationFile;
use super::CollectDefaultConfigurations::Fn as CollectDefaultConfigurations;
