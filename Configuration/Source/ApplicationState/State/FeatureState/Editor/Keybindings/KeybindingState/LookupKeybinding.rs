//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::LookupKeybinding: LookupKeybinding

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {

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

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {

	/// Return the resolved keybinding string for a command, or `None`.
	///
	/// Reactor mode: synchronous read of the latest immutable snapshot, with no
	/// mutex. Lookup precedence is unchanged: the first matching entry in
	/// insertion order wins.
	pub fn LookupKeybinding(&self, CommandID:&str) -> Option<String> {
		self.Handle.Read(|Snapshot| {
			Snapshot
				.Entries
				.iter()
				.find(|Entry| Entry.CommandID == CommandID)
				.map(|Entry| Entry.Keybinding.clone())
		})
	}
}

use std::sync::Arc;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering;

use parking_lot::Mutex;

use serde::Deserialize;

use serde::Serialize;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow;
