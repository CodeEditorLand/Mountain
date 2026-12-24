//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::GetDirtyCount: GetDirtyCount

impl Struct {
	/// Return the count of resources with unsaved changes.
	pub fn GetDirtyCount(&self) -> usize { self.DirtyURIs.lock().len() }
}

use std::collections::HashSet;
use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct;
