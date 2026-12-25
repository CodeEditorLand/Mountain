//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::GetStack: GetStack

impl Struct {
	/// Return all URIs in the stack (oldest first).
	pub fn GetStack(&self) -> Vec<String> { self.Inner.lock().Stack.clone() }
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
