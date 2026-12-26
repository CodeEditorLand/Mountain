//! # LibraryMountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor: typed provider registration reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed `RegisterProvider` and `UnregisterProvider`
//!   commands for the provider table, each carrying a one-shot reply that
//!   completes after the new snapshot is published.
//! - `ProviderRegistrationReactor::ProviderRegistrationReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the provider table after start.
//!   Its initial table is the snapshot supplied at spawn time; it never reads
//!   or writes another aggregate.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot>` from `Reactor::Latest` with no mutex and mirror
//!   `BBTreeMap`'s `read`/`scan`/`range_cloned`/`contains_key` surface, so
//!   read-only callers keep their synchronous code. Writes are typed commands
//!   sent to the owning actor.
//! - `Handle::Handle::new` constructs the initial empty snapshot without
//!   spawning a task, so it is valid outside a Tokio runtime. The actor is
//!   started lazily once, on the first async write, through a shared
//!   `tokio::sync::OnceCell`.
//! - `Handle::Handle` serializes writes issued through one handle (and its
//!   clones) with an async ordering gate, then awaits the actor's reply. Reads
//!   never take the gate.
//!
//! ## Limits
//!
//! - The aggregate owns at most one actor task; dropping every handle closes
//!   the mailbox and ends that task.
//! - Snapshots are immutable maps of `Arc<ProviderRegistrationDTO>` values: a
//!   write publishes a new map that shares every unchanged provider with the
//!   previous snapshot.
//! - `UnregisterProvider` always publishes a fresh snapshot, even when the
//!   handle was absent; the reply still reports `false` for an absent handle.

pub mod Command;

pub mod Handle;

pub mod ProviderRegistrationReactor;

pub mod Snapshot;

#[cfg(test)]
mod Test;
