//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::SetResolvedCache: SetResolvedCache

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

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingState::Struct,
		ResolvedKeybindingCache::Struct as ResolvedKeybindingCache,
		ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
	},
	dev_log,
};
