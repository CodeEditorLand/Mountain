//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Load::Fn: loads and merges all configuration files into the effective configuration stored in `ApplicationState`

/// Loads and merges all configuration files into the effective configuration
/// stored in `ApplicationState`.
///
/// Defaults come from `Runtime::ExtensionDefaults::Fn`, which folds the scanned
/// extensions' `contributes.configuration` / `configurationDefaults` rows onto
/// the generated `Land.ConfigurationModel/1` default tree; the layer cascade
/// and override precedence (`Default < User < Workspace < WorkspaceFolder <
/// Memory`) come from `Runtime::Layers`.
///
/// # Errors
///
/// Returns `Err` when configuration loading fails.
pub async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"config",
		"[ConfigurationProvider] Re-initializing and merging all \
		 configurations..."
	);

	let default_config =
		super::super::super::Runtime::ExtensionDefaults::Fn(Environment)?;

	let user_settings_path = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
		&Environment.ApplicationHandle,
	)
	.map(|p| p.join("settings.json"))
	.ok();

	let workspace_settings_path =
		Environment.ApplicationState.Workspace.GetConfigurationPath().clone();

	let user_config =
		ReadAndParseConfigurationFile(Environment, &user_settings_path).await?;

	let workspace_config =
		ReadAndParseConfigurationFile(Environment, &workspace_settings_path)
			.await?;

	// Per-folder `.vscode/settings.json` layers (workspaceFolder scope). In a
	// single-folder workspace that file is the workspace settings file
	// (vanilla semantics), so it is the workspaceFolder layer merged into the
	// global base here. In a multi-root workspace folder settings are
	// resource-scoped and are applied per read by `LoadFolderLayerForRead`,
	// never globally.
	let mut Folders =
		Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

	Folders.sort_by_key(|Folder| Folder.Index);

	let single_folder_config = if Folders.len() == 1 {
		if let Some(Folder) = Folders.first() {
			ReadAndParseConfigurationFile(
				Environment,
				&FolderSettingsPath(Folder),
			)
			.await?
		} else {
			Value::Object(Map::new())
		}
	} else {
		Value::Object(Map::new())
	};

	// The in-memory `Memory` target layer sits on top of every disk scope so
	// a memory override survives a later disk write that triggers this
	// re-merge. It is stored separately from the merged tree and re-applied on
	// every `Fn` and read.
	let memory_config =
		Environment.ApplicationState.Configuration.GetMemoryConfiguration();

	let merged = super::super::super::Runtime::Layers::Layers {
		Default: default_config,

		User: user_config,

		Workspace: workspace_config,

		WorkspaceFolder: single_folder_config,

		Memory: memory_config,
	}
	.Merge();

	let configuration_size =
		merged.as_object().map(|Object| Object.len()).unwrap_or(0);

	let final_config = MergedConfigurationStateDTO::Create(merged);

	// Publish the merged tree through
	// `ConfigurationState::SetGlobalConfiguration`,
	// the one global-configuration writer: default mode takes the locked
	// in-place write, `ReactorConfiguration` sends the typed replace to the
	// global scope's reactor and awaits the new immutable snapshot.
	#[cfg(not(feature = "ReactorConfiguration"))]
	Environment
		.ApplicationState
		.Configuration
		.SetGlobalConfiguration(final_config.Data);

	#[cfg(feature = "ReactorConfiguration")]
	Environment
		.ApplicationState
		.Configuration
		.SetGlobalConfiguration(final_config.Data)
		.await;

	dev_log!(
		"config",
		"[ConfigurationProvider] Configuration merged successfully with {} \
		 top-level keys.",
		configuration_size
	);

	Ok(())
}

use Common::Error::Common as Error_Common;
use serde_json::{Map, Value};

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	dev_log,
};
use super::super::Paths::{
	FolderSettingsPath::Fn as FolderSettingsPath,
	ReadAndParseConfigurationFile::Fn as ReadAndParseConfigurationFile,
};
