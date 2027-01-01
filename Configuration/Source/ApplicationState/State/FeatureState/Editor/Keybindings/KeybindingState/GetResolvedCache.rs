//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetResolvedCache: GetResolvedCache

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {

	/// Return the cached resolved rule list when its stamp still matches.
	pub fn GetResolvedCache(
		&self,

		Stamp:&ResolvedKeybindingStamp,
	) -> Option<serde_json::Value> {
		let Guard = self.Inner.lock();

		match Guard.ResolvedCache.as_ref() {
			Some(Cache) if Cache.Stamp == *Stamp => Some(Cache.Rules.clone()),

			_ => None,
		}
	}
}

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {

	/// Return the cached resolved rule list when its stamp still matches.
	///
	/// Reactor mode: synchronous read of the cache from the latest immutable
	/// snapshot, with no mutex. A cache whose stamp differs from `Stamp` is
	/// ignored, so a mutation that bumped the revision invalidates any cached
	/// list keyed on the older revision.
	pub fn GetResolvedCache(
		&self,

		Stamp:&ResolvedKeybindingStamp,
	) -> Option<serde_json::Value> {
		self.Handle.Read(|Snapshot| {
			match Snapshot.ResolvedCache.as_ref() {
				Some(Cache) if Cache.Stamp == *Stamp => {
					Some(Cache.Rules.clone())
				},

				_ => None,
			}
		})
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingState::KeybindingsKeybindingStateRow,
		ResolvedKeybindingStamp::KeybindingsResolvedKeybindingStamp as ResolvedKeybindingStamp,
	},
	dev_log,
};
