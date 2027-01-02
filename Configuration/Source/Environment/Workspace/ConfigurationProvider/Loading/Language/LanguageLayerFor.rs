//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LanguageLayerFor: merges every `[<a>][<b>]` override block in `Layer` naming `Identifier` into one settings map, single block last

/// Merges every `[<a>][<b>]` override block in `Layer` that names `Identifier`
/// into one settings map (multi-identifier blocks first, the single
/// `[<Identifier>]` block last). Used by `GetConfigurationValue` to overlay
/// language values on the effective base.
pub(crate) fn Fn(Layer: &Value, Identifier: &str) -> Map<String, Value> {
	let mut Merged = Map::new();

	for (_, Block) in MatchingLanguageBlocks(Layer, Identifier) {
		if let Some(BlockObject) = Block.as_object() {
			MergeSettingsTrees(&mut Merged, BlockObject);
		}
	}

	Merged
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
use super::{
	super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees,
	MatchingLanguageBlocks::Fn as MatchingLanguageBlocks,
};
