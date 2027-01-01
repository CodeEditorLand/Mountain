//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorDocuments"))]
impl Default for EditorWorkingCopy {

	fn default() -> Self {
		dev_log!(
			"workingcopy",

			"[WorkingCopyState] Initializing default working-copy state..."
		);

		Self {
			DirtyURIs:Arc::new(Mutex::new(bbtree::unsync::BBTreeSet::new())),
		}
	}
}

/// `ReactorDocuments` mode: the handle starts with an empty-set snapshot. No
/// task is spawned here, so `default()` stays valid outside a Tokio runtime;
/// the actor starts lazily on the first async write.
#[cfg(feature = "ReactorDocuments")]
impl Default for EditorWorkingCopy {

	fn default() -> Self {
		dev_log!(
			"workingcopy",

			"[WorkingCopyState] Initializing default working-copy state..."
		);

		Self { DirtyURIs:super::Reactor::Handle::Handle::new() }
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy,
	dev_log,
};
