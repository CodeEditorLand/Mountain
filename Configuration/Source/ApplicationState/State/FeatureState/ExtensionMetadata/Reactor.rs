//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor: typed extension metadata reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed `Merge`, `Get`, `Remove`, `Clear`, `GetAll`,
//!   `Len` and `Contains` commands for the extension metadata map, each
//!   carrying a one-shot reply. Write replies complete after the new snapshot
//!   is published.
//! - `ExtensionMetadataReactor::ExtensionMetadataReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the metadata map after start.
//!   Its initial map is copied from the snapshot supplied at spawn time; it
//!   never reads or writes another aggregate.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot>` from `Reactor::Latest` with no mutex, so
//!   read-only callers keep their synchronous code. Writes and actor reads are
//!   typed commands sent to the owning actor.
//! - `Handle::Handle::new` constructs the initial empty snapshot without
//!   spawning a task, so it is valid outside a Tokio runtime. The actor is
//!   started lazily once, on the first async command, through a shared
//!   `tokio::sync::OnceCell`.
//! - `Handle::Handle` serializes commands issued through one handle (and its
//!   clones) with an async ordering gate, then awaits the actor's reply.
//!   Snapshot reads never take the gate.
//! - The `Store` facade keeps one `&'static Handle` in a process-global
//!   `OnceLock`, preserving the default store's process-global semantics.
//!
//! ## Limits
//!
//! - The aggregate owns at most one actor task per handle; dropping every
//!   handle closes the mailbox and ends that task. The process-global handle
//!   lives for the process lifetime.
//! - Snapshots are immutable maps of `serde_json::Value`: a write publishes a
//!   new map cloned from the actor-owned map. `Merge` is shallow, so a nested
//!   object replaces the stored one whole.
//! - `Remove` and `Clear` always publish a fresh snapshot, even when nothing
//!   was removed.

pub mod Command;

pub mod Handle;

pub mod ExtensionMetadataReactor;

pub mod Snapshot;

#[cfg(test)]
mod Test;
