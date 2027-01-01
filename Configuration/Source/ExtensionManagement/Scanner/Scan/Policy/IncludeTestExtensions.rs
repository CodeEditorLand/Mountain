//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Policy::IncludeTestExtensions: IncludeTestExtensions

/// Returns true when the `Test` environment variable enables test-only
/// extensions (`1` or `true`).
pub(crate) fn Fn() -> bool {

	ExtensionScan::Policy::IsEnabled::Fn(
		ExtensionScan::Environment::TestEnvKey::Const,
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
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
