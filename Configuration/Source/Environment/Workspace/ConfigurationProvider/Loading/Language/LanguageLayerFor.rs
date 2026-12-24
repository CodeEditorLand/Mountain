//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LanguageLayerFor: leaf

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

use super::MatchingLanguageBlocks::Fn as MatchingLanguageBlocks;
use super::super::Merge::MergeSettingsTrees::Fn as MergeSettingsTrees;
use super::super::Load::Fn::Fn as Fn;
/// Merges every `[<a>][<b>]` override block in `Layer` that names `Identifier`
/// into one settings map (multi-identifier blocks first, the single
/// `[<Identifier>]` block last). Used by `GetConfigurationValue` to overlay
/// language values on the effective base.
pub(in crate::Environment::Workspace::ConfigurationProvider) fn Fn(
	Layer:&Value,

	Identifier:&str,
) -> Map<String, Value> {
	let mut Merged = Map::new();

	for (_, Block) in MatchingLanguageBlocks(Layer, Identifier) {
		if let Some(BlockObject) = Block.as_object() {
			MergeSettingsTrees(&mut Merged, BlockObject);
		}
	}

	Merged
}
