//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::ImplDefault: ImplDefault

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"history",
			"[NavigationHistoryState] Initializing default navigation history \
			 state..."
		);

		Self {
			Inner:Arc::new(Mutex::new(History { Index:0, Stack:Vec::new() })),
		}
	}
}
