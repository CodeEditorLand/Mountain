//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings: Keybindings

/// One lock's worth of keybinding state: the entry list and the resolved
/// cache share the same mutex so a cache write cannot interleave with an
/// entry mutation.
pub(crate) struct KeybindingsKeybindings {

	/// Registered keybinding entries in insertion order.
	pub(crate) Entries:Vec<KeybindingEntry>,

	/// Most recent resolved keybinding list, reused while the revision and
	/// user file stamp still match.
	pub(crate) ResolvedCache:Option<ResolvedKeybindingCache>,
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
		ResolvedKeybindingCache::KeybindingsResolvedKeybindingCache as ResolvedKeybindingCache,
	},
	dev_log,
};
