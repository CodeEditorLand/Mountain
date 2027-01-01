//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::ConstructConfigurationInitializationData: hosted config payload
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> Value` (async): builds the vanilla
//!   `IConfigurationInitData` payload for the hosted extension host from
//!   Mountain's merged configuration and settings files.
//! - The merged `GlobalConfiguration` map (defaults + user + workspace and, in
//!   a single-folder workspace, the workspace settings file, normalized) is
//!   sent as `defaults.contents`; the user settings file, workspace settings
//!   file and each open folder's `.vscode/settings.json` are sent as their own
//!   `userLocal`, `workspace` and `folders` layers so `inspect` and
//!   resource-scoped reads see the real scope of a value.
//! - Every settings layer is read through the one configuration loading owner
//!   (`ConfigurationProvider::Loading::ReadAndParseConfigurationFile`), which
//!   owns the `SettingsFileCache` parse cache (250 ms TTL, cleared on writes),
//!   so init data reuses the parses already published by `Loading::Load`
//!   instead of reading settings files again.
//!
//! ## Limits
//!
//! - Awaits the shared read owner; unreadable, missing or malformed files yield
//!   `{}` through that owner.

/// Builds the vanilla `IConfigurationInitData` payload for the hosted
/// extension host from Mountain's merged configuration and settings files.
///
/// The merged `GlobalConfiguration` map (defaults + user + workspace and, in a
/// single-folder workspace, the workspace settings file, normalized) is sent
/// as `defaults.contents`; the user settings file, workspace settings file and
/// each open folder's `.vscode/settings.json` are sent as their own
/// `userLocal`, `workspace` and `folders` layers so `inspect` and
/// resource-scoped reads see the real scope of a value.
pub(crate) async fn Fn(Environment:&MountainEnvironment) -> Value {

	let Merged =
		Environment.ApplicationState.Configuration.GetGlobalConfiguration();

	let UserPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
		&Environment.ApplicationHandle,
	)
		.map(|Directory| Directory.join("settings.json"))
		.ok();

	let WorkspacePath =
		Environment.ApplicationState.Workspace.GetConfigurationPath();

	let User = ReadAndParseConfigurationFile(Environment, &UserPath)
		.await
		.unwrap_or_else(|_| Value::Object(serde_json::Map::new()));

	let Workspace = ReadAndParseConfigurationFile(Environment, &WorkspacePath)
		.await
		.unwrap_or_else(|_| Value::Object(serde_json::Map::new()));

	let mut Folders:Vec<(Value, Value)> = Vec::new();

	for Folder in Environment.ApplicationState.Workspace.GetWorkSpaceFolders() {
		let Ok(Root) = Folder.URI.to_file_path() else {
			continue;
		};

		let Some(SettingsPath) = FolderSettingsPath(&Folder) else {
			continue;
		};

		let Settings =
			ReadAndParseConfigurationFile(Environment, &Some(SettingsPath))
				.await
				.unwrap_or_else(|_| Value::Object(serde_json::Map::new()));

		// `file::Fn` yields decoded URI components (Windows drive and
		// UNC forms included), the same shape `URI.revive` expects.
		Folders.push((
			crate::VSCode::base::common::uri::URI::file::Fn(
				Root.to_string_lossy().into_owned(),
			),

			Settings,
		));
	}

	let Scopes =
		crate::Environment::Workspace::ConfigurationProvider::Runtime::ExtensionProperties::ConfigurationScopes(
			Environment,
		);

	super::BuildConfigurationInitData::ConfigurationData(
		&Merged,

		&User,

		&Workspace,

		&Folders,

		&Scopes,
	)
}

use serde_json::Value;

use tauri::Manager;

use crate::Environment::{
	ConfigurationProvider::Loading::{
		FolderSettingsPath,
		ReadAndParseConfigurationFile,
	},
	MountainEnvironment::MountainEnvironment,
};
