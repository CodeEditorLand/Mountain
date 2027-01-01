//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::History: History

/// The history entries and the active cursor, read and moved together.
pub(crate) struct NavigationHistoryHistory {
	/// The ordered list of visited URIs (oldest first).
	pub(crate) Stack: Vec<String>,

	/// Current position in the stack (0-based). Points to the active entry.
	pub(crate) Index: usize,
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::dev_log;
