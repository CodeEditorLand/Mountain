//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings: the registered keybindings
//!
//! ## Contract
//!
//! - `KeybindingState`: holds dynamic keybinding entries in insertion order.
//! - `AddKeybinding(<CommandID>, <Keybinding>, <When>)`: removes every entry
//!   for `<CommandID>` and appends one with `Source: None`.
//! - `AddKeybindingFromSource(<CommandID>, <Keybinding>, <When>, <Source>)`:
//!   replaces only the entry with the same command and source.
//! - `RemoveKeybindingsBySource(<Source>) -> usize`: removes every entry from
//!   `<Source>` and returns the count removed.
//! - `RemoveKeybinding`/`LookupKeybinding`/`GetAllKeybindings`: remove by
//!   command, return the first matching binding, or clone all entries.
//! - Every mutation bumps `Revision`; `GetResolvedCache`/`SetResolvedCache`
//!   hold the resolved rule list keyed by that revision and the user
//!   `keybindings.json` file stamp, so callers never rebuild an unchanged list.
//! - Two storage modes share the same public read surface:
//!   - Default (`not(feature = "ReactorKeybindings")`): `MUST` keep the entry
//!     list and the resolved cache behind one mutex (`Inner:
//!     Arc<Mutex<Keybindings>>`): a cache write and an entry mutation cannot
//!     interleave, and there is no second lock to order. `Revision` is a
//!     standalone `Arc<AtomicU64>`. Every reader and writer is synchronous.
//!   - `ReactorKeybindings`: the whole aggregate (entry list in insertion
//!     order, revision and resolved cache) is owned by one typed
//!     `Reactor::KeybindingsReactor::KeybindingsReactor`, reached through a
//!     cheaply cloneable `Reactor::Handle::Handle`. There is no
//!     `Arc<Mutex<Keybindings>>` in this path. Reads stay synchronous and
//!     borrow the latest immutable
//!     `Arc<Reactor::Snapshot::ReactorSnapshotRowType>` published to
//!     `Reactor::Latest` with no lock; writes are typed commands sent to the
//!     owning actor, which mutates its owned aggregate, publishes a new
//!     snapshot and then replies. Entry mutations and resolved-cache writes are
//!     handled by the same actor, so they still cannot interleave.
//! - `Default` never spawns a task: the reactor-mode handle starts with an
//!   empty snapshot and lazily starts its actor on the first async write, so
//!   `KeybindingState::default()` is valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorKeybindings` the writers `AddKeybinding`,
//!   `AddKeybindingFromSource`, `RemoveKeybinding`, `RemoveKeybindingsBySource`
//!   and `SetResolvedCache` are `async fn`: each awaits its actor reply sent
//!   after the new snapshot is published. Their default-mode signatures and
//!   bodies are unchanged. Direct callers in Mountain are adapted with `#[cfg]`
//!   branches.
//! - All readers (`LookupKeybinding`, `GetAllKeybindings`, `GetRevision`,
//!   `GetResolvedCache`) keep their synchronous signatures in both modes.
//!
//! ## Limits
//!
//! - Does not validate key expressions or when-clauses.
//! - `LookupKeybinding` returns the first matching entry when several sources
//!   bind the same command.
//! - The cache stores the serialized JSON `Value`; a hit still clones it to
//!   return an owned value to the caller.

pub mod ResolvedKeybindingStamp;

mod ResolvedKeybindingCache;

pub mod KeybindingEntry;

#[cfg(not(feature = "ReactorKeybindings"))]
mod Keybindings;

pub mod KeybindingState;

/// Typed keybinding-state reactor (only compiled under `ReactorKeybindings`).
#[cfg(feature = "ReactorKeybindings")]
pub mod Reactor;

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use crate::dev_log;
