//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::SetResolvedCache: SetResolvedCache

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingCache::Struct as ResolvedKeybindingCache;

impl Struct {
	/// Cache a resolved rule list under the stamp it was built from.
	pub fn SetResolvedCache(
		&self,

		Stamp:ResolvedKeybindingStamp,

		Rules:serde_json::Value,
	) {
		self.Inner.lock().ResolvedCache =
			Some(ResolvedKeybindingCache { Stamp, Rules });
	}
}
