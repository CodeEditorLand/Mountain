//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor: workspace-state reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed write commands accepted by the workspace-state
//!   reactor: replace folders (reply carries the URI-based delta), set trust,
//!   set configuration path, set active document URI, replace window state and
//!   apply one focus event (reply carries the `WindowFocusTransition`).
//! - `WorkspaceStateReactor::WorkspaceStateReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the workspace aggregate after
//!   start. Its initial state is the snapshot supplied at spawn time; every
//!   write replaces the aggregate with a new immutable `Arc<Snapshot>` and
//!   publishes it to `Reactor::Latest` before replying, so synchronous readers
//!   never block on a mutex.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot>`; writes are sent to the owning actor. `new`
//!   spawns nothing, so `WorkspaceState::default()` is valid outside a Tokio
//!   runtime; the actor starts lazily once, on the first async write.
//!
//! ## Limits
//!
//! - At most one actor task per handle; dropping every handle closes the
//!   mailbox and ends the task.
//! - Snapshots are whole-aggregate immutable values; a write publishes a new
//!   `Arc<Snapshot>` rather than mutating readers' snapshots.

pub mod Command;

pub mod Snapshot;

pub mod WorkspaceStateReactor;

pub mod Handle;

#[cfg(test)]
mod Test;
