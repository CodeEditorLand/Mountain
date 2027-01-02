//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::MatchingLanguageBlocks: collects the override blocks in `Layer` that name `Identifier`, ordered least-specific first

/// Collects the override blocks in `Layer` that name `Identifier`, ordered
/// least-specific first: multi-identifier blocks before the single
/// `[<Identifier>]` block, so a single-language block wins when both define the
/// same key.
pub(crate) fn Fn<'a>(
	Layer: &'a Value,

	Identifier: &str,
) -> Vec<(&'a String, &'a Value)> {
	let Some(Object) = Layer.as_object() else {
		return Vec::new();
	};

	let mut Blocks: Vec<(&String, &Value)> = Vec::new();

	for (BlockKey, Block) in Object {
		if !IsLanguageOverrideKey(BlockKey) {
			continue;
		}

		if !LanguageIdentifiersOfKey(BlockKey)
			.iter()
			.any(|Each| *Each == Identifier)
		{
			continue;
		}

		Blocks.push((BlockKey, Block));
	}

	Blocks.sort_by_key(|(BlockKey, _)| {
		std::cmp::Reverse(LanguageIdentifiersOfKey(BlockKey.as_str()).len())
	});

	Blocks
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
	IsLanguageOverrideKey::Fn as IsLanguageOverrideKey,
	LanguageIdentifiersOfKey::Fn as LanguageIdentifiersOfKey,
};
