//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::GetResolvedCache: GetResolvedCache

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

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingState::Struct,
		ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
	},
	dev_log,
};
