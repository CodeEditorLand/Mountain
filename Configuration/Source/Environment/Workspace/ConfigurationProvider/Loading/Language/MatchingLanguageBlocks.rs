//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::MatchingLanguageBlocks: leaf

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

use super::IsLanguageOverrideKey::Fn as IsLanguageOverrideKey;
use super::LanguageIdentifiersOfKey::Fn as LanguageIdentifiersOfKey;
use super::super::Load::Fn::Fn as Fn;
/// Collects the override blocks in `Layer` that name `Identifier`, ordered
/// least-specific first: multi-identifier blocks before the single
/// `[<Identifier>]` block, so a single-language block wins when both define the
/// same key.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) fn Fn<'a>(
	Layer:&'a Value,

	Identifier:&str,
) -> Vec<(&'a String, &'a Value)> {
	let Some(Object) = Layer.as_object() else {
		return Vec::new();
	};

	let mut Blocks:Vec<(&String, &Value)> = Vec::new();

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
