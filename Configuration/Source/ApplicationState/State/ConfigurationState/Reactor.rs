//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor: per-scope configuration reactors
//!
//! ## Contract
//!
//! - `Command::Command::Replace { value, reply }`: the only write command; it
//!   carries the complete replacement tree for one scope and a one-shot reply
//!   that completes after the new snapshot has been published.
//! - `ConfigurationReactor::ConfigurationReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns one scope's tree after start.
//!   Its initial tree is the snapshot supplied at spawn time; it never reads or
//!   writes another scope.
//! - `Handle::Handle`: cheaply cloneable per-scope handle. Reads borrow the
//!   latest immutable `Arc<serde_json::Value>` snapshot from `Reactor::Latest`
//!   with no mutex; writes are sent to the owning scope's actor.
//! - `Handle::Handle::new` constructs the initial empty-object snapshot without
//!   spawning a task, so it is valid outside a Tokio runtime. The actor is
//!   started lazily once, on the first async write, through a shared
//!   `tokio::sync::OnceCell`, so concurrent first writes spawn a single actor
//!   whose initial state is the handle's snapshot at start.
//! - `Handle::Handle::Update` serializes read-modify-write updates issued
//!   through one handle (and its clones) with an async ordering gate, then
//!   awaits a `Replace` command; reads never take the gate.
//!
//! ## Limits
//!
//! - Each scope owns at most one actor task; dropping every handle closes the
//!   mailbox and ends that task.
//! - Snapshots are whole-tree immutable values: a write publishes a new
//!   `Arc<Value>` rather than mutating readers' trees.

pub mod Command;

pub mod ConfigurationReactor;

pub mod Handle;

#[cfg(test)]
mod Test;
