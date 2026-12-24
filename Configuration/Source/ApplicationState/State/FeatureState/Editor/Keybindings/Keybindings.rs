//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings: Keybindings

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingCache::Struct as ResolvedKeybindingCache;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct as KeybindingEntry;

/// One lock's worth of keybinding state: the entry list and the resolved
/// cache share the same mutex so a cache write cannot interleave with an
/// entry mutation.
pub(crate) struct Struct {
	/// Registered keybinding entries in insertion order.
	pub(crate) Entries:Vec<KeybindingEntry>,

	/// Most recent resolved keybinding list, reused while the revision and
	/// user file stamp still match.
	pub(crate) ResolvedCache:Option<ResolvedKeybindingCache>,
}
