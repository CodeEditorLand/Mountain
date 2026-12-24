//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::ImplDefault: ImplDefault

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use parking_lot::Mutex;
use serde::Deserialize;
use serde::Serialize;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings::Struct as Keybindings;

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"keybinding",
			"[KeybindingState] Initializing default keybinding state..."
		);

		Self {
			Inner:Arc::new(Mutex::new(Keybindings {
				Entries:Vec::new(),

				ResolvedCache:None,
			})),

			Revision:Arc::new(AtomicU64::new(0)),
		}
	}
}
