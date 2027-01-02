//! # LibraryMountain::Environment::Language::KeybindingProvider::State::KeybindingRule: one keybinding rule as stored in the resolved map

/// One keybinding rule as stored in the resolved map.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StateKeybindingRule {
	/// Key combination string from the contribution or registration.
	pub(crate) key: String,

	/// Command identifier to invoke; a leading `-` marks an unbind rule.
	pub(crate) command: String,

	/// Optional `when` clause kept as source text.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(crate) when: Option<String>,

	/// Optional arguments passed to the command.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(crate) args: Option<Value>,

	/// Provenance tag added during resolution; absent in the raw
	/// contribution JSON, so deserialization defaults it.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(crate) source: Option<String>,
}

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
