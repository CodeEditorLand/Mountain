//! # LibraryMountain::Environment::Language::KeybindingProvider::State::DynamicKeybindingsFile: leaf

/// File holding user-level dynamic keybindings (`keybinding:add`) across
/// restarts, beside the user `keybindings.json` in the app config dir.
pub(crate) const Const:&str = "dynamic-keybindings.json";

/// Persistence schema identifier for the dynamic-keybindings record.
///
/// The file is a typed versioned record owned by `Hosted::Persistence`
/// (schema `dynamic-keybindings`, entries `{ "bindings": [...] }`); a legacy
/// bare JSON array migrates on read.
pub(crate) const Schema:&str = "dynamic-keybindings";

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
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingEntry::Struct as KeybindingEntry,
		ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};
