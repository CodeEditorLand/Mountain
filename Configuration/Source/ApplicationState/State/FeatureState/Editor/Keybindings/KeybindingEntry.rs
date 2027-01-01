//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry: KeybindingEntry

/// A single registered dynamic keybinding entry.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeybindingsKeybindingEntry {
	/// Command identifier (e.g. "workbench.action.files.save").
	#[serde(rename = "CommandID", alias = "CommandId")]
	pub CommandID: String,

	/// Key expression (e.g. "ctrl+s", "cmd+shift+p").
	pub Keybinding: String,

	/// Optional when-clause (e.g. "editorFocus && !editorReadonly").
	pub When: Option<String>,

	/// Origin of the entry: extension identifier for
	/// `RegisterExtensionKeybindings`, `None` for `keybinding:add` entries
	/// registered without an owner.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Source: Option<String>,
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::dev_log;
