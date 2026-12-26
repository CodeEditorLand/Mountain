//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Policy::IncludeTestExtensions: IncludeTestExtensions

/// Returns true when the `Test` environment variable enables test-only
/// extensions (`1` or `true`).
pub(in crate::ExtensionManagement::Scanner) fn Fn() -> bool {

	ExtensionScan::Policy::IsEnabled::Fn(
		ExtensionScan::Environment::TestEnvKey::Const,
	)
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
