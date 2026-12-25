//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::ImplDefault: ImplDefault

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

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingState::Struct,
		Keybindings::Struct as Keybindings,
	},
	dev_log,
};
