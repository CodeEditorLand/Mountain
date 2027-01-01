//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorNavigation"))]
impl Default for NavigationHistoryNavigationHistoryStateRow {
	fn default() -> Self {
		dev_log!(
			"history",
			"[NavigationHistoryState] Initializing default navigation history \
			 state..."
		);

		Self {
			Inner: Arc::new(Mutex::new(History {
				Index: 0,
				Stack: Vec::new(),
			})),
		}
	}
}

/// `ReactorNavigation` mode: the handle starts with an empty aggregate snapshot
/// (no entries, cursor zero). No task is spawned here, so `default()` stays
/// valid outside a Tokio runtime; the actor starts lazily on the first async
/// write.
#[cfg(feature = "ReactorNavigation")]
impl Default for NavigationHistoryNavigationHistoryStateRow {
	fn default() -> Self {
		dev_log!(
			"history",
			"[NavigationHistoryState] Initializing default navigation history \
			 state..."
		);

		Self { Handle: super::super::Reactor::Handle::Handle::new() }
	}
}

#[cfg(not(feature = "ReactorNavigation"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorNavigation"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow,
	dev_log,
};

#[cfg(not(feature = "ReactorNavigation"))]
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::NavigationHistoryHistory as History;
