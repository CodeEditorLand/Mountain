//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp: ResolvedKeybindingStamp

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;

/// Identifies the state a cached resolved keybinding list was built from:
/// the dynamic-entry revision plus the user `keybindings.json` file stamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Dynamic-entry revision when the list was resolved.
	pub Revision:u64,

	/// Modification time of the user `keybindings.json`, or `None` when the
	/// file is absent or its metadata could not be read.
	pub Modified:Option<std::time::SystemTime>,

	/// Length in bytes of the user `keybindings.json`, `0` when absent.
	pub Length:u64,
}
