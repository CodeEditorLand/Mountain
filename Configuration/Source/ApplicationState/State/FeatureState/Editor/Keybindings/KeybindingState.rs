//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState: KeybindingState
//!
//! ## Contract
//!
//! - Default (`not(feature = "ReactorKeybindings")`): entries and resolved
//!   cache live behind one `Arc<Mutex<Keybindings>>`; `Revision` is a
//!   standalone `Arc<AtomicU64>`. Every reader and writer is synchronous.
//! - `ReactorKeybindings`: the whole aggregate (entries, revision and resolved
//!   cache) is owned by one typed
//!   `Reactor::KeybindingsReactor::KeybindingsReactor`, reached through a
//!   cheaply cloneable `Reactor::Handle::Handle`. There is no
//!   `Arc<Mutex<Keybindings>>` in this path. Reads stay synchronous and borrow
//!   the latest immutable `Arc<Reactor::Snapshot::ReactorSnapshotRowType>`
//!   published to `Reactor::Latest` with no lock; writes are typed commands
//!   sent to the owning actor, which mutates its owned aggregate, publishes a
//!   new snapshot and then replies. `Default` never spawns a task: the actor
//!   starts lazily on the first async write, so `KeybindingState::default()` is
//!   valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorKeybindings` the writers `AddKeybinding`,
//!   `AddKeybindingFromSource`, `RemoveKeybinding`, `RemoveKeybindingsBySource`
//!   and `SetResolvedCache` are `async fn`: each awaits its actor reply sent
//!   after the new snapshot is published. Their default-mode signatures and
//!   bodies are unchanged.
//! - All readers (`LookupKeybinding`, `GetAllKeybindings`, `GetRevision`,
//!   `GetResolvedCache`) keep their synchronous signatures in both modes.
//!
//! ## Limits
//!
//! - Does not validate key expressions or when-clauses.
//! - `LookupKeybinding` returns the first matching entry when several sources
//!   bind the same command.
//! - Reactor mode starts at most one Tokio task, on the first async write; a
//!   state that is only read never starts a task.

/// Stores dynamically registered keyboard shortcuts.
#[cfg(not(feature = "ReactorKeybindings"))]
#[derive(Clone)]
pub struct KeybindingsKeybindingStateRow {
	/// Entries and resolved cache behind one mutex.
	Inner: Arc<Mutex<Keybindings>>,

	/// Monotonic counter bumped on every entry mutation; cached resolved
	/// lists keyed on an older revision are ignored.
	Revision: Arc<AtomicU64>,
}

/// Stores dynamically registered keyboard shortcuts.
///
/// `ReactorKeybindings` mode: one cheaply cloneable handle to the typed
/// keybinding-state reactor that solely owns the aggregate.
#[cfg(feature = "ReactorKeybindings")]
#[derive(Clone)]
pub struct KeybindingsKeybindingStateRow {
	/// Handle to the keybinding-state reactor.
	Handle: super::Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod AddKeybinding;

pub mod AddKeybindingFromSource;

pub mod RemoveKeybindingsBySource;

pub mod RemoveKeybinding;

pub mod LookupKeybinding;

pub mod GetAllKeybindings;

pub mod GetRevision;

pub mod GetResolvedCache;

pub mod SetResolvedCache;

#[cfg(all(test, not(feature = "ReactorKeybindings")))]
mod Test;

#[cfg(not(feature = "ReactorKeybindings"))]
use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

#[cfg(not(feature = "ReactorKeybindings"))]
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

#[cfg(not(feature = "ReactorKeybindings"))]
use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings::KeybindingsKeybindings as Keybindings,
	dev_log,
};
