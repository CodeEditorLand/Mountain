//! # LibraryMountain::Environment::Language::KeybindingProvider::State::KeybindingRule: leaf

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
/// One keybinding rule as stored in the resolved map.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(in crate::Environment::Language::KeybindingProvider) struct Struct {
	/// Key combination string from the contribution or registration.
	pub(in crate::Environment::Language::KeybindingProvider) key:String,

	/// Command identifier to invoke; a leading `-` marks an unbind rule.
	pub(in crate::Environment::Language::KeybindingProvider) command:String,

	/// Optional `when` clause kept as source text.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(in crate::Environment::Language::KeybindingProvider) when:Option<String>,

	/// Optional arguments passed to the command.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(in crate::Environment::Language::KeybindingProvider) args:Option<Value>,

	/// Provenance tag added during resolution; absent in the raw
	/// contribution JSON, so deserialization defaults it.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(in crate::Environment::Language::KeybindingProvider) source:Option<String>,
}
