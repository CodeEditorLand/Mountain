//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::RemoveKeybinding: RemoveKeybinding

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {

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

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {

	/// Remove all dynamic keybindings for a command.
	///
	/// # Reactor mode
	///
	/// Under `ReactorKeybindings` this is an `async fn`: it sends a typed
	/// `RemoveKeybinding` command to the owning keybinding reactor and awaits
	/// the reply sent after the new immutable snapshot is published. The
	/// default-mode signature is the synchronous locked mutation.
	pub async fn RemoveKeybinding(&self, CommandID:&str) {
		self.Handle.RemoveKeybinding(CommandID).await;

		dev_log!(
			"keybinding",

			"[KeybindingState] Keybinding removed for: {}",

			CommandID
		);
	}
}

#[cfg(not(feature = "ReactorKeybindings"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorKeybindings"))]
use std::sync::atomic::AtomicU64;

#[cfg(not(feature = "ReactorKeybindings"))]
use std::sync::atomic::Ordering;

#[cfg(not(feature = "ReactorKeybindings"))]
use parking_lot::Mutex;

use serde::Deserialize;

use serde::Serialize;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow;
