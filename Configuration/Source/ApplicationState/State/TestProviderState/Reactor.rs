//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor: test-provider reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed writes accepted by the test-provider reactor for
//!   controllers and active runs.
//! - `TestProviderReactor::TestProviderReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the test-provider state after
//!   start. Every command mutates the owned state, publishes a new immutable
//!   `Arc<Snapshot::Snapshot>` and then replies.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable snapshot from `Reactor::Latest` with no mutex; writes are async
//!   typed commands sent through an ordering gate to the owning actor.
//! - `Handle::Handle::new` constructs an empty snapshot without spawning a
//!   task, so it is valid outside a Tokio runtime. The actor starts lazily
//!   once, on the first async write, through a shared `tokio::sync::OnceCell`.
//!
//! ## Limits
//!
//! - One actor task per state; dropping every handle closes the mailbox and
//!   ends that task.
//! - Snapshots clone the owned maps on publish; the published `Arc` itself is
//!   immutable, so readers never observe a partially applied write.

pub mod Command;

pub mod Handle;

pub mod Snapshot;

pub mod TestProviderReactor;

#[cfg(test)]
mod Test;

#[cfg(test)]
pub mod TestHelpers;
