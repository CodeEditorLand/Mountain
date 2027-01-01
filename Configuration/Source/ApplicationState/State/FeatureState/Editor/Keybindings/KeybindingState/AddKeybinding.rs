//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::AddKeybinding: AddKeybinding

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {
	/// Register a dynamic keybinding (replaces any existing entry for the same
	/// command).
	pub fn AddKeybinding(
		&self,

		CommandID: String,

		Keybinding: String,

		When: Option<String>,
	) {
		let mut Guard = self.Inner.lock();

		Guard.Entries.retain(|E| E.CommandID != CommandID);

		Guard.Entries.push(KeybindingEntry {
			CommandID: CommandID.clone(),
			Keybinding,
			Source: None,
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

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {
	/// Register a dynamic keybinding (replaces any existing entry for the same
	/// command).
	///
	/// # Reactor mode
	///
	/// Under `ReactorKeybindings` this is an `async fn`: it sends a typed
	/// `AddKeybinding` command to the owning keybinding reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The
	/// default-mode signature is the synchronous locked mutation.
	pub async fn AddKeybinding(
		&self,

		CommandID: String,

		Keybinding: String,

		When: Option<String>,
	) {
		self.Handle.AddKeybinding(CommandID.clone(), Keybinding, When).await;

		dev_log!(
			"keybinding",
			"[KeybindingState] Keybinding added for: {}",
			CommandID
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
