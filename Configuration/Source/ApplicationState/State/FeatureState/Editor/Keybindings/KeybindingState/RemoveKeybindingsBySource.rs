//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::RemoveKeybindingsBySource: RemoveKeybindingsBySource

impl Struct {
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

use std::sync::Arc;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering;

use parking_lot::Mutex;

use serde::Deserialize;

use serde::Serialize;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct;
