//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetAllKeybindings: GetAllKeybindings

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {

	/// Return all registered dynamic keybinding entries.
	pub fn GetAllKeybindings(&self) -> Vec<KeybindingEntry> {
		self.Inner.lock().Entries.clone()
	}
}

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {

	/// Return all registered dynamic keybinding entries.
	///
	/// Reactor mode: synchronous clone of the entries from the latest immutable
	/// snapshot, with no mutex and in insertion order.
	pub fn GetAllKeybindings(&self) -> Vec<KeybindingEntry> {
		self.Handle.Read(|Snapshot| Snapshot.Entries.clone())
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
		KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
		KeybindingState::KeybindingsKeybindingStateRow,
	},
	dev_log,
};
