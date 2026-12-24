//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::GetAllDirty: GetAllDirty

impl Struct {
	/// Return all URIs with unsaved changes.
	pub fn GetAllDirty(&self) -> Vec<String> {
		self.DirtyURIs.lock().iter().cloned().collect()
	}
}

use std::collections::HashSet;
use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct;
