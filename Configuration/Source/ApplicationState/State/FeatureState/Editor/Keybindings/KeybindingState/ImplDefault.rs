//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorKeybindings"))]
impl Default for KeybindingsKeybindingStateRow {
	fn default() -> Self {
		dev_log!(
			"keybinding",
			"[KeybindingState] Initializing default keybinding state..."
		);

		Self {
			Inner: Arc::new(Mutex::new(Keybindings {
				Entries: Vec::new(),

				ResolvedCache: None,
			})),

			Revision: Arc::new(AtomicU64::new(0)),
		}
	}
}

/// `ReactorKeybindings` mode: the handle starts with an empty aggregate
/// snapshot (no entries, revision zero, no resolved cache). No task is spawned
/// here, so `default()` stays valid outside a Tokio runtime; the actor starts
/// lazily on the first async write.
#[cfg(feature = "ReactorKeybindings")]
impl Default for KeybindingsKeybindingStateRow {
	fn default() -> Self {
		dev_log!(
			"keybinding",
			"[KeybindingState] Initializing default keybinding state..."
		);

		Self { Handle: super::super::Reactor::Handle::Handle::new() }
	}
}

#[cfg(not(feature = "ReactorKeybindings"))]
use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

#[cfg(not(feature = "ReactorKeybindings"))]
use parking_lot::Mutex;

use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow,
	dev_log,
};

#[cfg(not(feature = "ReactorKeybindings"))]
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings::KeybindingsKeybindings as Keybindings;
