//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::GetAllDirty: GetAllDirty

impl Struct {

	/// Return all URIs with unsaved changes.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn GetAllDirty(&self) -> Vec<String> {
		self.DirtyURIs.lock().iter().cloned().collect()
	}

	/// Return all URIs with unsaved changes from the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn GetAllDirty(&self) -> Vec<String> {
		self.DirtyURIs.Snapshot().iter().cloned().collect()
	}
}

use std::{collections::HashSet, sync::Arc};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct,
	dev_log,
};
