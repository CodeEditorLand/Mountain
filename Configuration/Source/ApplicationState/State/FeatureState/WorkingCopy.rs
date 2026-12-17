//! # Mountain::ApplicationState::State::FeatureState::WorkingCopy: which documents are dirty
//!
//! ## What this is
//!
//! Holds the dirty flag for each document URI and reports which documents are
//! dirty and how many.
//!
//! ## What it refuses
//!
//! - A phantom dirty document: the getters read the same map that `SetDirty`
//!   writes, so a count cannot include a document that was never marked.

use std::{collections::HashSet, sync::Arc};

use parking_lot::Mutex;

use crate::dev_log;

/// Tracks which URIs have unsaved changes (dirty state).
/// Drives the dirty dot in editor tabs and the explorer badge count.
#[derive(Clone)]
pub struct WorkingCopyState {
	DirtyUris:Arc<Mutex<HashSet<String>>>,
}

impl Default for WorkingCopyState {
	fn default() -> Self {
		dev_log!(
			"workingcopy",
			"[WorkingCopyState] Initializing default working-copy state..."
		);

		Self { DirtyUris:Arc::new(Mutex::new(HashSet::new())) }
	}
}

impl WorkingCopyState {
	/// Returns `true` if the given URI has unsaved changes.
	pub fn IsDirty(&self, URI:&str) -> bool {
		self.DirtyUris.lock().contains(URI)
	}

	/// Mark a URI as dirty or clean.
	pub fn SetDirty(&self, URI:&str, Dirty:bool) {
		let mut Guard = self.DirtyUris.lock();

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

	/// Return all URIs with unsaved changes.
	pub fn GetAllDirty(&self) -> Vec<String> {
		self.DirtyUris.lock().iter().cloned().collect()
	}

	/// Return the count of resources with unsaved changes.
	pub fn GetDirtyCount(&self) -> usize { self.DirtyUris.lock().len() }
}
