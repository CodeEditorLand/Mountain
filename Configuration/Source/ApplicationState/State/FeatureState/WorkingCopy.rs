//! # LibraryMountain::ApplicationState::State::FeatureState::WorkingCopy: which documents are dirty
//!
//! ## Contract
//!
//! - `WorkingCopyState`: holds `DirtyURIs`, the set of URIs with unsaved
//!   changes behind `Arc<Mutex<HashSet<String>>>`.
//! - `SetDirty(<URI>, <Dirty>) -> ()`: inserts `<URI>` when `<Dirty>` is
//!   `true`, removes it otherwise.
//! - `IsDirty(<URI>) -> bool`, `GetAllDirty() -> Vec<String>` and
//!   `GetDirtyCount() -> usize`: read that same set.
//! - `MUST` read and write one map: the getters observe exactly what `SetDirty`
//!   wrote, so no URI can be reported dirty without having been marked.
//!
//! ## Limits
//!
//! - Does not track content, revisions or per-window scoping; the flag is a
//!   plain set membership.
//! - `GetAllDirty` returns URIs in `HashSet` iteration order.

use std::{collections::HashSet, sync::Arc};

use parking_lot::Mutex;

use crate::dev_log;

/// Tracks which URIs have unsaved changes (dirty state).
/// Drives the dirty dot in editor tabs and the explorer badge count.
#[derive(Clone)]
pub struct WorkingCopyState {

	/// URIs currently marked dirty, behind a shared mutex.
	DirtyURIs:Arc<Mutex<HashSet<String>>>,
}

impl Default for WorkingCopyState {

	fn default() -> Self {
		dev_log!(
			"workingcopy",

			"[WorkingCopyState] Initializing default working-copy state..."
		);

		Self { DirtyURIs:Arc::new(Mutex::new(HashSet::new())) }
	}
}

impl WorkingCopyState {

	/// Returns `true` if the given URI has unsaved changes.
	pub fn IsDirty(&self, URI:&str) -> bool {
		self.DirtyURIs.lock().contains(URI)
	}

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

	/// Return all URIs with unsaved changes.
	pub fn GetAllDirty(&self) -> Vec<String> {
		self.DirtyURIs.lock().iter().cloned().collect()
	}

	/// Return the count of resources with unsaved changes.
	pub fn GetDirtyCount(&self) -> usize { self.DirtyURIs.lock().len() }
}
