//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy: which documents are dirty
//!
//! ## Contract
//!
//! - `Struct`: holds `DirtyURIs`, the set of URIs with unsaved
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

/// Tracks which URIs have unsaved changes (dirty state).
/// Drives the dirty dot in editor tabs and the explorer badge count.
#[derive(Clone)]
pub struct Struct {
	/// URIs currently marked dirty, behind a shared mutex.
	DirtyURIs:Arc<Mutex<HashSet<String>>>,
}

pub mod ImplDefault;
pub mod IsDirty;
pub mod SetDirty;
pub mod GetAllDirty;
pub mod GetDirtyCount;

use std::collections::HashSet;
use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
