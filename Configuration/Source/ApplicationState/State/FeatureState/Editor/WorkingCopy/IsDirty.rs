//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::IsDirty: IsDirty

impl EditorWorkingCopy {
	/// Returns `true` if the given URI has unsaved changes.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn IsDirty(&self, URI: &str) -> bool {
		self.DirtyURIs.lock().contains(URI)
	}

	/// Returns `true` if the given URI has unsaved changes in the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn IsDirty(&self, URI: &str) -> bool { self.DirtyURIs.contains(URI) }
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy,
	dev_log,
};
