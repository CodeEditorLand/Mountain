//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetAllKeybindings: GetAllKeybindings

impl Struct {
	/// Return all registered dynamic keybinding entries.
	pub fn GetAllKeybindings(&self) -> Vec<KeybindingEntry> {
		self.Inner.lock().Entries.clone()
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingEntry::Struct as KeybindingEntry,
		KeybindingState::Struct,
	},
	dev_log,
};
