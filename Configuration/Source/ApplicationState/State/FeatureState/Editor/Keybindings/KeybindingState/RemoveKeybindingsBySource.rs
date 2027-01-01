//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::RemoveKeybindingsBySource: RemoveKeybindingsBySource

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {

	/// Remove every dynamic keybinding registered by a source. Returns the
	/// number of entries removed so callers can report it.
	pub fn RemoveKeybindingsBySource(&self, Source:&str) -> usize {
		let mut Guard = self.Inner.lock();

		let Before = Guard.Entries.len();

		Guard.Entries.retain(|E| E.Source.as_deref() != Some(Source));

		let Removed = Before - Guard.Entries.len();

		if Removed > 0 {
			self.Revision.fetch_add(1, Ordering::Release);
		}

		dev_log!(
			"keybinding",

			"[KeybindingState] {} keybinding(s) removed for source: {}",

			Removed,

			Source
		);

		Removed
	}
}

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {

	/// Remove every dynamic keybinding registered by a source. Returns the
	/// number of entries removed so callers can report it.
	///
	/// # Reactor mode
	///
	/// Under `ReactorKeybindings` this is an `async fn`: it sends a typed
	/// `RemoveKeybindingsBySource` command to the owning keybinding reactor and
	/// awaits the reply carrying the removed count after the new immutable
	/// snapshot is published. The default-mode signature is the synchronous
	/// locked mutation.
	pub async fn RemoveKeybindingsBySource(&self, Source:&str) -> usize {
		let Removed = self.Handle.RemoveKeybindingsBySource(Source).await;

		dev_log!(
			"keybinding",

			"[KeybindingState] {} keybinding(s) removed for source: {}",

			Removed,

			Source
		);

		Removed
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
