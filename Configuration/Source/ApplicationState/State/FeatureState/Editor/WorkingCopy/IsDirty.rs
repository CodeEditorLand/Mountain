//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::IsDirty: IsDirty

impl Struct {
	/// Returns `true` if the given URI has unsaved changes.
	pub fn IsDirty(&self, URI:&str) -> bool {
		self.DirtyURIs.lock().contains(URI)
	}
}

use std::collections::HashSet;
use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct;
