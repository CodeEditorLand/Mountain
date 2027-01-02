//! # LibraryMountain::Environment::Language::KeybindingProvider::State::HydratedDynamicFiles: dynamic files whose persisted user entries have already been hydrated into the in-memory `KeybindingState` during this process

/// Dynamic files whose persisted user entries have already been hydrated into
/// the in-memory `KeybindingState` during this process. Keyed by file path so
/// environments and tests with different config directories stay independent.
pub(crate) static Const: std::sync::OnceLock<
	std::sync::Mutex<BBTreeSet<String>>,
> = std::sync::OnceLock::new();

use std::sync::Arc;

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use bbtree::unsync::BBTreeSet;

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
		ResolvedKeybindingStamp::KeybindingsResolvedKeybindingStamp as ResolvedKeybindingStamp,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};
