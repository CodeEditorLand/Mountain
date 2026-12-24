//! # LibraryMountain::Environment::Language::KeybindingProvider::State::HydratedDynamicFiles: leaf

use std::sync::Arc;
use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::Trait as _,
};
use async_trait::async_trait;
use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct as KeybindingEntry,
	ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};
/// Dynamic files whose persisted user entries have already been hydrated into
/// the in-memory `KeybindingState` during this process. Keyed by file path so
/// environments and tests with different config directories stay independent.
pub(in crate::Environment::Language::KeybindingProvider) static Const:std::sync::OnceLock<
	std::sync::Mutex<std::collections::HashSet<String>>,
> = std::sync::OnceLock::new();
