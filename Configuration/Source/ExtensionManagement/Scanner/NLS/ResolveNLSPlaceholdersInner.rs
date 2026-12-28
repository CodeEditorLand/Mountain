//! # LibraryMountain::ExtensionManagement::Scanner::NLS::ResolveNLSPlaceholdersInner: ResolveNLSPlaceholdersInner

/// Internal NLS walker that also counts substitutions made vs. unresolved
/// placeholders it saw, so the outer scanner can log a one-line summary per
/// extension.
pub(in crate::ExtensionManagement::Scanner) fn Fn(
	Value:&mut Value,

	NLS:&Map<String, Value>,

	Replaced:&mut u32,

	Unresolved:&mut u32,
) {
	Hosted::ExtensionManifest::ResolveCounted(Value, NLS, Replaced, Unresolved);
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
