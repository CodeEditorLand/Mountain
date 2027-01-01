//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Snapshot: Snapshot

/// Immutable snapshot of the keybinding aggregate.
///
/// The actor replaces the whole snapshot on every write; readers borrow the
/// latest published `Arc<Struct>` and clone only the entries or cached rules
/// they need.
#[derive(Clone)]
pub struct ReactorSnapshotRowType {
	/// Registered keybinding entries in insertion order.
	pub(crate) Entries: Vec<KeybindingEntry>,

	/// Monotonic counter bumped on every entry mutation; cached resolved lists
	/// keyed on an older revision are ignored.
	pub(crate) Revision: u64,

	/// Most recent resolved keybinding list, reused while the revision and
	/// user file stamp still match.
	pub(crate) ResolvedCache: Option<ResolvedKeybindingCache>,
}

impl ReactorSnapshotRowType {
	/// Empty keybinding aggregate: no entries, revision zero and no resolved
	/// cache.
	pub fn new() -> Self {
		Self { Entries: Vec::new(), Revision: 0, ResolvedCache: None }
	}
}

use super::super::{
	KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
	ResolvedKeybindingCache::KeybindingsResolvedKeybindingCache as ResolvedKeybindingCache,
};
