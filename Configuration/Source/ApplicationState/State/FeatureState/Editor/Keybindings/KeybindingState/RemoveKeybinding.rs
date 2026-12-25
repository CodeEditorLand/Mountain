//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::RemoveKeybinding: RemoveKeybinding

impl Struct {
	/// Remove all dynamic keybindings for a command.
	pub fn RemoveKeybinding(&self, CommandID:&str) {
		let mut Guard = self.Inner.lock();

		let Before = Guard.Entries.len();

		Guard.Entries.retain(|E| E.CommandID != CommandID);

		if Guard.Entries.len() != Before {
			self.Revision.fetch_add(1, Ordering::Release);
		}

		dev_log!(
			"keybinding",
			"[KeybindingState] Keybinding removed for: {}",
			CommandID
		);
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
