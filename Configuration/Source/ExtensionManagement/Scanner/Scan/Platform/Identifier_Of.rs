//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Platform::Identifier_Of: Identifier_Of

/// The canonical identifier string for one scanned description:
/// `identifier.value` when present, else `publisher.name`, else `name`.
pub(in crate::ExtensionManagement::Scanner) fn Fn(
	Description:&ExtensionDescriptionStateDTO,
) -> String {

	Description
		.Identifier
		.get("value")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| {
			if Description.Publisher.is_empty() {
				Description.Name.clone()
			} else {
				format!("{}.{}", Description.Publisher, Description.Name)
			}
		})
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
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
