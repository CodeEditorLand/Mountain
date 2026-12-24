//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::AddKeybindingFromSource: AddKeybindingFromSource

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct as KeybindingEntry;

impl Struct {
	/// Register a dynamic keybinding owned by a source (extension
	/// identifier). Unlike `AddKeybinding` this does NOT displace entries
	/// for the same command from other sources - an extension contributing
	/// a binding must not silently erase a user-registered one. It replaces
	/// only its own previous entry for the same command.
	pub fn AddKeybindingFromSource(
		&self,

		CommandID:String,

		Keybinding:String,

		When:Option<String>,

		Source:String,
	) {
		let mut Guard = self.Inner.lock();

		Guard.Entries.retain(|E| {
			!(E.CommandID == CommandID
				&& E.Source.as_deref() == Some(Source.as_str()))
		});

		Guard.Entries.push(KeybindingEntry {
			CommandID:CommandID.clone(),
			Keybinding,
			Source:Some(Source.clone()),
			When,
		});

		self.Revision.fetch_add(1, Ordering::Release);

		dev_log!(
			"keybinding",
			"[KeybindingState] Keybinding added for: {} (source: {})",
			CommandID,
			Source
		);
	}
}
