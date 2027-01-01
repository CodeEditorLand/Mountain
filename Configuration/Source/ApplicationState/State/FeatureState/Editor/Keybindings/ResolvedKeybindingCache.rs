//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingCache: ResolvedKeybindingCache

/// Cached resolved rule list paired with the stamp it was built from.
#[derive(Clone)]
pub(crate) struct KeybindingsResolvedKeybindingCache {
	pub(crate) Stamp: ResolvedKeybindingStamp,

	pub(crate) Rules: serde_json::Value,
}

use std::sync::Arc;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering;

use parking_lot::Mutex;

use serde::Deserialize;

use serde::Serialize;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::KeybindingsResolvedKeybindingStamp as ResolvedKeybindingStamp;
