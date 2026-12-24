//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Platform::Platform_From_Folder: Platform_From_Folder

/// The platform encoded in an extension folder name
/// (`<publisher>.<name>-<version>-<platform>`), when the folder carries one.
pub(in crate::ExtensionManagement::Scanner) fn Fn(
	FolderName:&str,

	Description:&ExtensionDescriptionStateDTO,
) -> Option<String> {
	let Identifier = Identifier_Of::Fn(Description);

	if Identifier.is_empty() || Description.Version.is_empty() {
		return None;
	}

	let Prefix = format!("{}-{}-", Identifier, Description.Version);

	if FolderName.len() <= Prefix.len() {
		return None;
	}

	let Head = FolderName.get(..Prefix.len())?;

	if !Head.eq_ignore_ascii_case(&Prefix) {
		return None;
	}

	Normalise_Platform::Fn(FolderName.get(Prefix.len()..)?)
}

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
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
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ApplicationState::Struct as ApplicationState,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::ExtensionManagement::Scanner::Scan::Platform::Identifier_Of;
use crate::ExtensionManagement::Scanner::Scan::Platform::Normalise_Platform;
