//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::SetDirty: SetDirty

impl Struct {

	/// Mark a URI as dirty or clean.
	#[cfg(not(feature = "ReactorDocuments"))]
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

	/// Mark a URI as dirty or clean through the typed working-copy reactor.
	#[cfg(feature = "ReactorDocuments")]
	pub async fn SetDirty(&self, URI:&str, Dirty:bool) {
		self.DirtyURIs.set_dirty(URI, Dirty).await;

		if Dirty {
			dev_log!(
				"workingcopy",

				"[WorkingCopyState] URI marked dirty: {}",

				URI
			);
		} else {
			dev_log!(
				"workingcopy",

				"[WorkingCopyState] URI marked clean: {}",

				URI
			);
		}
	}
}

use std::{collections::HashSet, sync::Arc};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct,
	dev_log,
};
