//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::SetDirty: SetDirty

use std::collections::HashSet;
use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct;

impl Struct {
	/// Mark a URI as dirty or clean.
	pub fn SetDirty(&self, URI:&str, Dirty:bool) {
		let mut Guard = self.DirtyURIs.lock();

		if Dirty {
			Guard.insert(URI.to_owned());

			dev_log!(
				"workingcopy",
				"[WorkingCopyState] URI marked dirty: {}",
				URI
			);
		} else {
			Guard.remove(URI);

			dev_log!(
				"workingcopy",
				"[WorkingCopyState] URI marked clean: {}",
				URI
			);
		}
	}
}
