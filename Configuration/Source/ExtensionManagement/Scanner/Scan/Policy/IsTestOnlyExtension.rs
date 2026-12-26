//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Policy::IsTestOnlyExtension: IsTestOnlyExtension

/// Returns true when an extension directory name is a test-only extension.
pub(in crate::ExtensionManagement::Scanner) fn Fn(Name:&str) -> bool {

	ExtensionScan::Deny::TestOnlyExtensions::Const
		.iter()
		.any(|TestOnly| *TestOnly == Name)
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
