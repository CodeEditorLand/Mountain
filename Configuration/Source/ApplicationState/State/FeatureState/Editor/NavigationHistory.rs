//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory: the back and forward history
//!
//! ## Contract
//!
//! - `CanGoBack() -> bool`: `true` when the stack is non-empty and `Index > 0`.
//! - `CanGoForward() -> bool`: `true` when the stack is non-empty and `Index +
//!   1 < len`.
//! - `GoBack() -> Option<String>` and `GoForward() -> Option<String>`: move the
//!   cursor one entry and return the URI now active.
//! - `Push(<URI>) -> ()`: truncates the forward tail at `Index + 1` and appends
//!   `<URI>`, making it the active entry.
//! - `Clear() -> ()` empties the stack; `GetStack() -> Vec<String>` returns the
//!   URIs oldest first.
//! - `MUST` keep `Index` pointing at the active entry, and at 0 when the stack
//!   is empty.
//! - Refuses a step past either end: `GoBack` at `Index == 0` and `GoForward`
//!   at the last entry return `None` (mechanism: `Option`).
//! - Two storage modes share the same public surface:
//!   - Default (`not(feature = "ReactorNavigation")`): `MUST` read and move the
//!     stack and its cursor under one lock, so a concurrent reader never sees
//!     one without the other and there is no lock-order rule between the stack
//!     and the cursor (mechanism: one `Mutex<History>`; the former two-lock
//!     `Stack`/`Index` TOCTOU is gone). Every reader and writer is synchronous.
//!   - `ReactorNavigation`: the whole aggregate (stack and cursor) is owned by
//!     one typed `Reactor::NavigationHistoryReactor::NavigationHistoryReactor`,
//!     reached through a cheaply cloneable `Reactor::Handle::Handle`. There is
//!     no `Arc<Mutex<History>>` in this path. Reads stay synchronous and borrow
//!     the latest immutable `Arc<Reactor::Snapshot::ReactorSnapshotRowType>` published to
//!     `Reactor::Latest` with no lock; writes are typed commands sent to the
//!     owning actor, which mutates its owned aggregate, publishes a new
//!     snapshot and then replies.
//! - `Default` never spawns a task: the reactor-mode handle starts with an
//!   empty snapshot and lazily starts its actor on the first async write, so
//!   `NavigationHistoryState::default()` is valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorNavigation` the mutators `Push`, `GoBack`, `GoForward` and
//!   `Clear` are `async fn`: each awaits its actor reply sent after the new
//!   snapshot is published. Their default-mode signatures and bodies are
//!   unchanged. Direct callers in Mountain are adapted with `#[cfg]` branches.
//! - All getters (`CanGoBack`, `CanGoForward`, `GetStack`) keep their
//!   synchronous signatures in both modes.
//!
//! ## Limits
//!
//! - Does not deduplicate entries or cap the stack length.
//! - `GoBack` and `GoForward` return the URI now active, not the one left.
//!
//! Because: the stack and the cursor are one invariant - a cursor without its
//! stack names no entry - so they share one lock and no lock order exists.

#[cfg(not(feature = "ReactorNavigation"))]
mod History;

pub mod NavigationHistoryState;

/// Typed navigation-history reactor (only compiled under `ReactorNavigation`).
#[cfg(feature = "ReactorNavigation")]
pub mod Reactor;

#[cfg(all(test, not(feature = "ReactorNavigation")))]
mod Test;

use std::sync::Arc;

use parking_lot::Mutex;

use crate::dev_log;
