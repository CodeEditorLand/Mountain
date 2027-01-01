//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::SetResolvedCache: SetResolvedCache

#[cfg(not(feature = "ReactorKeybindings"))]
impl KeybindingsKeybindingStateRow {
	/// Cache a resolved rule list under the stamp it was built from.
	pub fn SetResolvedCache(
		&self,

		Stamp: ResolvedKeybindingStamp,

		Rules: serde_json::Value,
	) {
		self.Inner.lock().ResolvedCache =
			Some(ResolvedKeybindingCache { Stamp, Rules });
	}
}

#[cfg(feature = "ReactorKeybindings")]
impl KeybindingsKeybindingStateRow {
	/// Cache a resolved rule list under the stamp it was built from.
	///
	/// # Reactor mode
	///
	/// Under `ReactorKeybindings` this is an `async fn`: it sends a typed
	/// `SetResolvedCache` command to the owning keybinding reactor and awaits
	/// the reply sent after the new immutable snapshot is published. The write
	/// is handled by the same actor as entry mutations, so it cannot interleave
	/// with one. The default-mode signature is the synchronous locked write.
	pub async fn SetResolvedCache(
		&self,

		Stamp: ResolvedKeybindingStamp,

		Rules: serde_json::Value,
	) {
		self.Handle.SetResolvedCache(Stamp, Rules).await;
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
		ResolvedKeybindingCache::KeybindingsResolvedKeybindingCache as ResolvedKeybindingCache,
		ResolvedKeybindingStamp::KeybindingsResolvedKeybindingStamp as ResolvedKeybindingStamp,
	},
	dev_log,
};
