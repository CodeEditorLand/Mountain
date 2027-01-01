//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy: which documents are dirty
//!
//! ## Contract
//!
//! - `EditorWorkingCopy`: holds `DirtyURIs`, the set of URIs with unsaved
//!   changes behind `Arc<Mutex<bbtree::unsync::BBTreeSet<String>>>` in default
//!   mode.
//! - `SetDirty(<URI>, <Dirty>) -> ()`: inserts `<URI>` when `<Dirty>` is
//!   `true`, removes it otherwise.
//! - `IsDirty(<URI>) -> bool`, `GetAllDirty() -> Vec<String>` and
//!   `GetDirtyCount() -> usize`: read that same set.
//! - `MUST` read and write one map: the getters observe exactly what `SetDirty`
//!   wrote, so no URI can be reported dirty without having been marked.
//! - Two storage modes share the same public read surface:
//!   - Default (`not(feature = "ReactorDocuments")`): the dirty set is behind
//!     `Arc<parking_lot::Mutex<bbtree::unsync::BBTreeSet<String>>>`; `SetDirty`
//!     is synchronous.
//!   - `ReactorDocuments`: the dirty set is owned by its own typed working-copy
//!     reactor (`Reactor::WorkingCopyReactor::WorkingCopyReactor`) reached
//!     through a cheaply cloneable handle (`Reactor::Handle::Handle`). Reads
//!     borrow the latest immutable `Arc<BBTreeSet<String>>` snapshot from
//!     `Reactor::Latest` with no lock; `SetDirty` sends a typed `SetDirty`
//!     command to the owning actor, which mutates its owned set, publishes a
//!     new immutable snapshot and then replies.
//! - `Default` never spawns a task: the reactor-mode handle starts with an
//!   empty set snapshot and lazily starts its actor on the first async write,
//!   so `WorkingCopy::default()` is valid outside a Tokio runtime.
//! - `IsDirty`, `GetAllDirty` and `GetDirtyCount` stay synchronous in both
//!   modes and read the latest snapshot.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorDocuments` the writer `SetDirty` is `async fn`: it awaits
//!   its actor's reply after the new snapshot is published. Its default-mode
//!   signature and body are unchanged.
//! - All readers keep their signatures in both modes.
//!
//! ## Limits
//!
//! - Does not track content, revisions or per-window scoping; the flag is a
//!   plain set membership.
//! - `GetAllDirty` returns URIs in ascending key order.
//! - Reactor mode starts at most one actor task, on the first async write; a
//!   state that is only read never starts a task.

/// Tracks which URIs have unsaved changes (dirty state).
/// Drives the dirty dot in editor tabs and the explorer badge count.
#[derive(Clone)]
pub struct EditorWorkingCopy {
	/// URIs currently marked dirty, behind a shared mutex in default mode.
	#[cfg(not(feature = "ReactorDocuments"))]
	DirtyURIs: Arc<Mutex<bbtree::unsync::BBTreeSet<String>>>,

	/// URIs currently marked dirty, owned by the working-copy reactor in
	/// `ReactorDocuments` mode.
	#[cfg(feature = "ReactorDocuments")]
	DirtyURIs: Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod IsDirty;

pub mod SetDirty;

pub mod GetAllDirty;

pub mod GetDirtyCount;

/// Typed dirty working-copy reactor (only compiled under
/// `ReactorDocuments`).
#[cfg(feature = "ReactorDocuments")]
pub mod Reactor;

#[cfg(test)]
mod Test;

use std::sync::Arc;

#[cfg(not(feature = "ReactorDocuments"))]
use parking_lot::Mutex;

use crate::dev_log;
