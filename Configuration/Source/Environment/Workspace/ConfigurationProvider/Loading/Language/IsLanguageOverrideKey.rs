//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::IsLanguageOverrideKey: returns `true` for a `[<language>]` override block key (`[rust]`, `[typescript][javascript]`)

/// Returns `true` for a `[<language>]` override block key (`[rust]`,
/// `[typescript][javascript]`). Dotted keys inside such blocks are normalized
/// like top-level settings keys.
pub(crate) fn Fn(Key: &str) -> bool {
	Key.starts_with('[') && Key.ends_with(']')
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::DTO::Workspace::{
		MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
		WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
