//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetRevision: GetRevision

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {

	/// Current revision of the dynamic keybinding entries; cache stamps
	/// carry it so a mutation invalidates any previously resolved list.
	pub fn GetRevision(&self) -> u64 { self.Revision.load(Ordering::Acquire) }
}

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {

	/// Current revision of the dynamic keybinding entries; cache stamps carry
	/// it so a mutation invalidates any previously resolved list.
	///
	/// Reactor mode: synchronous read of the revision from the latest immutable
	/// snapshot, with no mutex.
	pub fn GetRevision(&self) -> u64 {
		self.Handle.Read(|Snapshot| Snapshot.Revision)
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
