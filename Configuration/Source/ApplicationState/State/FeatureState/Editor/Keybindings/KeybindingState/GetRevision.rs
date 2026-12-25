//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetRevision: GetRevision

impl Struct {
	/// Current revision of the dynamic keybinding entries; cache stamps
	/// carry it so a mutation invalidates any previously resolved list.
	pub fn GetRevision(&self) -> u64 { self.Revision.load(Ordering::Acquire) }
}

use std::sync::Arc;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering;

use parking_lot::Mutex;

use serde::Deserialize;

use serde::Serialize;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct;
