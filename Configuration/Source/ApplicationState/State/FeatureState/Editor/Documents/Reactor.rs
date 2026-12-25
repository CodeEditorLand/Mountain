//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor: open-document reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed writes accepted by the document reactor:
//!   `AddOrUpdate { uri, document, reply }`, `Remove { uri, reply }` and `Clear
//!   { reply }`. `Remove` returns the removed document through its reply.
//! - `DocumentReactor::DocumentReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the open-document `BBTreeMap` after start. Every command
//!   mutates the owned map, publishes a new immutable `Arc<BBTreeMap<String,
//!   DocumentStateDTO>>` snapshot and then replies.
//! - `Handle::Handle`: cheaply cloneable handle. Reads (`read`, `scan`,
//!   `contains_key`, `Snapshot`) borrow the latest immutable snapshot from
//!   `Reactor::Latest` with no mutex; writes (`insert`, `update`, `remove`,
//!   `clear`) are async typed commands sent to the owning actor.
//! - `Handle::Handle::new` constructs an empty-map snapshot without spawning a
//!   task, so it is valid outside a Tokio runtime. The actor is started lazily
//!   once, on the first async write, through a shared `tokio::sync::OnceCell`.
//! - `Handle::Handle::update` serializes read-modify-write updates issued
//!   through one handle (and its clones) with an async ordering gate, then
//!   awaits an `AddOrUpdate` command; readers never take the gate.
//!
//! ## Limits
//!
//! - One actor task per state; dropping every handle closes the mailbox and
//!   ends that task.
//! - Snapshots are whole-map immutable values: a write publishes a new map
//!   rather than mutating readers' snapshot.

pub mod Command;

pub mod DocumentReactor;

pub mod Handle;

#[cfg(test)]
mod Test;
