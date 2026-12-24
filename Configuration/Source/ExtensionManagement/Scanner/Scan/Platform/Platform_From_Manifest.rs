//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Platform::Platform_From_Manifest: Platform_From_Manifest

/// The platform stamped into a manifest's `__metadata.targetPlatform`, when
/// present and concrete.
pub(in crate::ExtensionManagement::Scanner) fn Fn(Manifest:&Value) -> Option<String> {
	Manifest
		.get("__metadata")
		.and_then(|Metadata| Metadata.get("targetPlatform"))
		.and_then(Value::as_str)
		.and_then(Normalise_Platform::Fn)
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

use crate::ExtensionManagement::Scanner::Scan::Platform::Normalise_Platform;
