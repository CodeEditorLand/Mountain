//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState: KeybindingState

/// Stores dynamically registered keyboard shortcuts.
#[derive(Clone)]
pub struct Struct {
	/// Entries and resolved cache behind one mutex.
	Inner:Arc<Mutex<Keybindings>>,

	/// Monotonic counter bumped on every entry mutation; cached resolved
	/// lists keyed on an older revision are ignored.
	Revision:Arc<AtomicU64>,
}

pub mod ImplDefault;

pub mod AddKeybinding;

pub mod AddKeybindingFromSource;

pub mod RemoveKeybindingsBySource;

pub mod RemoveKeybinding;

pub mod LookupKeybinding;

pub mod GetAllKeybindings;

pub mod GetRevision;

pub mod GetResolvedCache;

pub mod SetResolvedCache;

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings::Struct as Keybindings,
	dev_log,
};
