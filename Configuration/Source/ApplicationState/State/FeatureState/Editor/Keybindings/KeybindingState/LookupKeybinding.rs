//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::LookupKeybinding: LookupKeybinding

impl Struct {
	/// Return the resolved keybinding string for a command, or `None`.
	pub fn LookupKeybinding(&self, CommandID:&str) -> Option<String> {
		self.Inner
			.lock()
			.Entries
			.iter()
			.find(|E| E.CommandID == CommandID)
			.map(|E| E.Keybinding.clone())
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
