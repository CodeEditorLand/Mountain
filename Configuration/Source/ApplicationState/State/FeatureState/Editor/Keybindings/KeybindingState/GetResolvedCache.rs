//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetResolvedCache: GetResolvedCache

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp;

impl Struct {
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
