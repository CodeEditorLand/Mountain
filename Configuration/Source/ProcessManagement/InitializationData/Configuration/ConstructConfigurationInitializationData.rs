//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::ConstructConfigurationInitializationData: hosted config payload
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> Value`: builds the vanilla `IConfigurationInitData`
//!   payload for the hosted extension host from Mountain's merged configuration
//!   and settings files.
//! - The merged `GlobalConfiguration` map (defaults + user + workspace and, in
//!   a single-folder workspace, the workspace settings file, normalized) is
//!   sent as `defaults.contents`; the user settings file, workspace settings
//!   file and each open folder's `.vscode/settings.json` are sent as their own
//!   `userLocal`, `workspace` and `folders` layers so `inspect` and
//!   resource-scoped reads see the real scope of a value.
//!
//! ## Limits
//!
//! - Reads settings files synchronously; unreadable files yield `{}`.

/// Builds the vanilla `IConfigurationInitData` payload for the hosted
/// extension host from Mountain's merged configuration and settings files.
///
/// The merged `GlobalConfiguration` map (defaults + user + workspace and, in a
/// single-folder workspace, the workspace settings file, normalized) is sent
/// as `defaults.contents`; the user settings file, workspace settings file and
/// each open folder's `.vscode/settings.json` are sent as their own
/// `userLocal`, `workspace` and `folders` layers so `inspect` and
/// resource-scoped reads see the real scope of a value.
pub(crate) fn Fn(Environment:&MountainEnvironment) -> Value {

	let Merged =
		Environment.ApplicationState.Configuration.GetGlobalConfiguration();

	let UserPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
		&Environment.ApplicationHandle,
	)
		.map(|Directory| Directory.join("settings.json"))
		.ok();

	let WorkspacePath =
		Environment.ApplicationState.Workspace.GetConfigurationPath();

	let User = super::ReadSettingsFile::Fn(UserPath.as_deref());

	let Workspace = super::ReadSettingsFile::Fn(WorkspacePath.as_deref());

	let Folders:Vec<(Value, Value)> = Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.into_iter()
		.filter_map(|Folder| {
			let Root = Folder.URI.to_file_path().ok()?;

			let SettingsPath = Root.join(".vscode").join("settings.json");

			let Settings =
				super::ReadSettingsFile::Fn(Some(SettingsPath.as_path()));

			// `file::Fn` yields decoded URI components (Windows drive and
			// UNC forms included), the same shape `URI.revive` expects.
			Some((
				crate::VSCode::base::common::uri::URI::file::Fn(
					Root.to_string_lossy().into_owned(),
				),

				Settings,
			))
		})
		.collect();

	super::BuildConfigurationInitData::Fn(&Merged, &User, &Workspace, &Folders)
}

use serde_json::Value;

use tauri::Manager;

use crate::Environment::MountainEnvironment::MountainEnvironment;
