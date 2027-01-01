//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::GetDirtyCount: GetDirtyCount

impl EditorWorkingCopy {

	/// Return the count of resources with unsaved changes.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn GetDirtyCount(&self) -> usize { self.DirtyURIs.lock().len() }

	/// Return the count of resources with unsaved changes in the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn GetDirtyCount(&self) -> usize { self.DirtyURIs.len() }
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy,
	dev_log,
};

