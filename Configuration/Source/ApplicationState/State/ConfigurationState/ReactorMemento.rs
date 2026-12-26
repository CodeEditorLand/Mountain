//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento: per-scope memento reactors
//!
//! ## Contract
//!
//! - `Command::Command`: typed `GetValue`, `GetAll`, `SetValue`, `ClearValue`,
//!   `ReplaceAll` and `ClearAll` commands for one memento scope's map, each
//!   carrying a one-shot reply. Write replies complete after the new snapshot
//!   has been published and carry the value or map that the write replaced
//!   (captured atomically inside the actor), so change events report accurate
//!   old values even when writers race.
//! - `MementoReactor::MementoReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns one scope's memento map after start. Its initial map is copied
//!   from the snapshot supplied at spawn time; it never reads or writes another
//!   scope.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot>` from `Reactor::Latest` with no mutex, so
//!   `GetGlobalMemento`, `GetWorkSpaceMemento`, `GetGlobalMementoValue` and
//!   `GetWorkSpaceMementoValue` stay synchronous in both modes. Writes are
//!   typed commands sent to the owning scope's actor.
//! - `Handle::Handle::new` constructs the initial empty snapshot without
//!   spawning a task, so it is valid outside a Tokio runtime. The actor is
//!   started lazily once, on the first async write, through a shared
//!   `tokio::sync::OnceCell`.
//! - `Handle::Handle` serializes write commands issued through one handle (and
//!   its clones) with an async ordering gate, then awaits the actor's reply.
//!   Snapshot reads never take the gate.
//! - `Handle::Handle::{SwapValue, TakeValue, ReplaceAllReturningOld,
//!   ClearAllReturningOld}` return the old value/map captured in the same actor
//!   command as the write. `SetValue`, `ClearValue`, `ReplaceAll` and
//!   `ClearAll` keep their original signatures and discard the old value.
//! - `ReplaceAll` clears the actor-owned map and inserts every supplied entry,
//!   matching the default `ReplaceMemento` semantics and ordering (ascending
//!   key order in the published `BBTreeMap` snapshot). `ClearAll` publishes an
//!   empty snapshot.
//!
//! ## Limits
//!
//! - Each scope owns at most one actor task; dropping every handle closes the
//!   mailbox and ends that task.
//! - Snapshots are immutable maps of `serde_json::Value`: a write publishes a
//!   new map cloned from the actor-owned map rather than mutating readers'
//!   snapshots.

pub mod Command;

pub mod Handle;

pub mod MementoReactor;

pub mod Snapshot;

#[cfg(test)]
mod Test;
