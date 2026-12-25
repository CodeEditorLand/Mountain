//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor: markers reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed writes accepted by the markers reactor for
//!   custom documents, status bar items, SCM providers/groups/resources and the
//!   provider-handle/active-provider counters.
//! - `MarkersReactor::MarkersReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the marker state after start. Every command mutates the owned
//!   state, publishes a new immutable `Arc<Snapshot::Snapshot>` and then
//!   replies.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable snapshot from `Reactor::Latest` with no mutex; writes are async
//!   typed commands sent through an ordering gate to the owning actor.
//! - `Handle::Handle::new` constructs an empty snapshot (next SCM provider
//!   handle 1, active provider 0) without spawning a task, so it is valid
//!   outside a Tokio runtime. The actor starts lazily once, on the first async
//!   write, through a shared `tokio::sync::OnceCell`.
//!
//! ## Limits
//!
//! - One actor task per state; dropping every handle closes the mailbox and
//!   ends that task.
//! - Snapshots share unchanged values through `Arc`: a write clones only the
//!   touched DTO/map branch and publishes a new snapshot.

pub mod Command;

pub mod Handle;

pub mod MarkersReactor;

pub mod Snapshot;

#[cfg(test)]
mod Test;
