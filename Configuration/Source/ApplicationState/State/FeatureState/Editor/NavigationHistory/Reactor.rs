//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor: navigation-history reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed writes accepted by the navigation-history
//!   reactor: `Push`, `GoBack`, `GoForward` and `Clear`.
//! - `Snapshot::ReactorSnapshotRowType`: immutable snapshot of the aggregate:
//!   the URI stack oldest first and the active cursor index.
//! - `NavigationHistoryReactor::NavigationHistoryReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the navigation history after
//!   start. Its initial state is the snapshot supplied at spawn time; every
//!   write replaces the aggregate with a new immutable `Arc<Snapshot>` and
//!   publishes it to `Reactor::Latest` before replying, so synchronous readers
//!   never block on a mutex. Every stack and cursor move is handled by the same
//!   actor, preserving the default mode's rule that a reader never sees the
//!   stack without its cursor.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot>`; writes are sent to the owning actor. `new`
//!   spawns nothing, so `NavigationHistoryState::default()` is valid outside a
//!   Tokio runtime; the actor starts lazily once, on the first async write.
//!
//! ## Limits
//!
//! - At most one actor task per handle; dropping every handle closes the
//!   mailbox and ends the task.
//! - Snapshots are whole-aggregate immutable values; a write publishes a new
//!   `Arc<Snapshot>` rather than mutating readers' snapshots.
//! - Writes are self-contained commands evaluated against the actor-owned
//!   state, so no caller-side write-ordering gate is needed: the actor's
//!   mailbox serializes them.

pub mod Command;

pub mod Snapshot;

pub mod NavigationHistoryReactor;

pub mod Handle;

#[cfg(test)]
mod Test;
