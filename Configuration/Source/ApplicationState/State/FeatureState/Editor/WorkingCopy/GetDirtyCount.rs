//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::GetDirtyCount: GetDirtyCount

impl Struct {

	/// Return the count of resources with unsaved changes.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn GetDirtyCount(&self) -> usize { self.DirtyURIs.lock().len() }

	/// Return the count of resources with unsaved changes in the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn GetDirtyCount(&self) -> usize { self.DirtyURIs.len() }
}

use std::{collections::HashSet, sync::Arc};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct,
	dev_log,
};
