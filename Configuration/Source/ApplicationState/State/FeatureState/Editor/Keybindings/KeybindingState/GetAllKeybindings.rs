//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetAllKeybindings: GetAllKeybindings

impl Struct {
	/// Return all registered dynamic keybinding entries.
	pub fn GetAllKeybindings(&self) -> Vec<KeybindingEntry> {
		self.Inner.lock().Entries.clone()
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct as KeybindingEntry;
