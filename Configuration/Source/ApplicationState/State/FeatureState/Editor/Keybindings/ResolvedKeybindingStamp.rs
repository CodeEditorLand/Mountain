//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp: ResolvedKeybindingStamp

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

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use serde::{Deserialize, Serialize};

use crate::dev_log;
