//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::AddKeybindingFromSource: AddKeybindingFromSource

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {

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

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {

	/// Register a dynamic keybinding owned by a source (extension
	/// identifier). Unlike `AddKeybinding` this does NOT displace entries for
	/// the same command from other sources - an extension contributing a
	/// binding must not silently erase a user-registered one. It replaces only
	/// its own previous entry for the same command.
	///
	/// # Reactor mode
	///
	/// Under `ReactorKeybindings` this is an `async fn`: it sends a typed
	/// `AddKeybindingFromSource` command to the owning keybinding reactor and
	/// awaits the reply sent after the new immutable snapshot is published. The
	/// default-mode signature is the synchronous locked mutation.
	pub async fn AddKeybindingFromSource(
		&self,

		CommandID:String,

		Keybinding:String,

		When:Option<String>,

		Source:String,
	) {
		self.Handle
			.AddKeybindingFromSource(
				CommandID.clone(),

				Keybinding,

				When,

				Source.clone(),
			)
			.await;

		dev_log!(
			"keybinding",

			"[KeybindingState] Keybinding added for: {} (source: {})",

			CommandID,

			Source
		);
	}
}

#[cfg(not(feature = "ReactorKeybindings"))]
use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

#[cfg(not(feature = "ReactorKeybindings"))]
use parking_lot::Mutex;

use serde::{Deserialize, Serialize};

#[cfg(not(feature = "ReactorKeybindings"))]
use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
		KeybindingState::KeybindingsKeybindingStateRow,
	},
	dev_log,
};

#[cfg(feature = "ReactorKeybindings")]
use crate::{ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow, dev_log};
