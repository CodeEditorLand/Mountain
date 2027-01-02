//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Platform::Platform_From_Folder: Platform_From_Folder

/// The platform encoded in an extension folder name
/// (`<publisher>.<name>-<version>-<platform>`), when the folder carries one.
pub(in crate::ExtensionManagement::Scanner) fn Fn(
	FolderName: &str,

	Description: &ExtensionDescriptionStateDTO,
) -> Option<String> {
	let Identifier = Identifier_Of::Fn(Description);

	Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_From_Folder::Fn(
		FolderName,

		&Identifier,

		&Description.Version,
	)
}

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::{
		DTO::Type,
		ReadDirectory::Fn as ReadDirectory,
		ReadFile::Fn as ReadFile,
	},
	Probe::ExtensionScan,
};
use futures::future::join_all;
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::ApplicationState::StateApplicationState as ApplicationState,
	},
	Environment::Utility,
	ExtensionManagement::Scanner::Scan::Platform::Identifier_Of,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
