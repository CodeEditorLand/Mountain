//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Platform::Platform_From_Manifest: Platform_From_Manifest

/// The platform stamped into a manifest's `__metadata.targetPlatform`, when
/// present and concrete.
pub(in crate::ExtensionManagement::Scanner) fn Fn(
	Manifest: &Value,
) -> Option<String> {
	Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_From_Manifest::Fn(Manifest)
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
