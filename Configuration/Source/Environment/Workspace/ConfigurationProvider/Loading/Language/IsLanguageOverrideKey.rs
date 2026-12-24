//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::IsLanguageOverrideKey: leaf

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;
use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::Load::Fn::Fn as Fn;
/// Returns `true` for a `[<language>]` override block key (`[rust]`,
/// `[typescript][javascript]`). Dotted keys inside such blocks are normalized
/// like top-level settings keys.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(Key:&str) -> bool {
	Key.starts_with('[') && Key.ends_with(']')
}
