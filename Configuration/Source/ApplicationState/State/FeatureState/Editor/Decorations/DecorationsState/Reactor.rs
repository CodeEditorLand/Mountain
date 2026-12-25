//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor: typed decoration reactors
//!
//! ## Contract
//!
//! - `EntryCommand::Command` / `EntryReactor::EntryReactor` /
//!   `EntryHandle::Handle`: the decoration entries aggregate. `SetDecoration`
//!   stores or overwrites one URI's JSON value; `ClearDecoration` removes one
//!   URI; both publish a new immutable snapshot before replying.
//! - `TypeKeyCommand::Command` / `TypeKeyReactor::TypeKeyReactor` /
//!   `TypeKeyHandle::Handle`: the known decoration type keys aggregate.
//!   `RegisterTypeKey` inserts a key only when absent and replies `true` only
//!   for a newly inserted key; every registration publishes a new immutable
//!   snapshot before replying.
//! - The two aggregates are independent: each has its own actor, snapshot cell
//!   and write-ordering gate, so decoration writes never serialize against
//!   type-key registrations and a type key survives every decoration clear.
//! - Each handle's `new` constructs its empty snapshot without spawning a task,
//!   so it is valid outside a Tokio runtime. Each actor starts lazily once, on
//!   that aggregate's first async write, through a shared
//!   `tokio::sync::OnceCell`.
//! - Handles serialize writes issued through one handle (and its clones) with
//!   an async ordering gate, then await the actor's reply. Reads never take the
//!   gate.
//!
//! ## Limits
//!
//! - Each aggregate owns at most one actor task; dropping every handle closes
//!   the mailbox and ends that task.
//! - Snapshots are whole-map / whole-set immutable values: a write publishes a
//!   fresh snapshot rather than mutating readers' snapshot.

pub mod EntryCommand;

pub mod EntryHandle;

pub mod EntryReactor;

pub mod EntrySnapshot;

pub mod TypeKeyCommand;

pub mod TypeKeyHandle;

pub mod TypeKeyReactor;

pub mod TypeKeySnapshot;

#[cfg(test)]
mod Test;
