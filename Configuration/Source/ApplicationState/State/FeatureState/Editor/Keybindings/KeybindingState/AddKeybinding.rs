//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::AddKeybinding: AddKeybinding

impl Struct {
	/// Register a dynamic keybinding (replaces any existing entry for the same
	/// command).
	pub fn AddKeybinding(
		&self,

		CommandID:String,

		Keybinding:String,

		When:Option<String>,
	) {
		let mut Guard = self.Inner.lock();

		Guard.Entries.retain(|E| E.CommandID != CommandID);

		Guard.Entries.push(KeybindingEntry {
			CommandID:CommandID.clone(),
			Keybinding,
			Source:None,
			When,
		});

		self.Revision.fetch_add(1, Ordering::Release);

		dev_log!(
			"keybinding",
			"[KeybindingState] Keybinding added for: {}",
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
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct as KeybindingEntry;
