//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor: terminal registry reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed writes accepted by the registry actor: registry
//!   mutations (`AddOrUpdate`, `Remove`, `Clear`), identifier allocation
//!   (`AllocateIdentifier`), revived-id bookkeeping (`InsertRevivedID`,
//!   `PopRevivedID`), auto-reply rules (`InstallAutoReply`, `ClearAutoReplies`)
//!   and per-terminal DTO updates (`UpdateTitle`, `UpdateShellType`,
//!   `UpdateCwd`, `Start`, `AppendOutput`).
//! - `TerminalRegistryReactor::TerminalRegistryReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the terminal registry after
//!   start. Its initial state is the snapshot supplied at spawn time.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<Snapshot>` from `Reactor::Latest` with no mutex; writes are
//!   sent to the owning actor and await its reply after the new snapshot has
//!   been published.
//! - `Handle::Handle::new` constructs the initial empty-registry snapshot
//!   without spawning a task, so `TerminalState::default()` is valid outside a
//!   Tokio runtime. The actor starts lazily once, on the first async write,
//!   through a shared `tokio::sync::OnceCell`, so concurrent first writes spawn
//!   a single actor whose initial state is the handle's snapshot at start.
//! - `Handle::Handle` serializes writes issued through one handle (and its
//!   clones) with an async ordering gate; reads never take the gate.
//!
//! ## Limits
//!
//! - The aggregate owns one actor task; dropping every handle closes the
//!   mailbox and ends that task.
//! - Snapshots are immutable maps of `Arc<TerminalStateDTO>` values: a write
//!   publishes a new map that shares every unchanged terminal with the previous
//!   snapshot. The touched terminal's DTO is cloned once per publish so readers
//!   never observe a partially mutated terminal; `PendingOutput` is part of
//!   that clone while a terminal is buffering pre-start output.
//! - Per-terminal DTO runtime handles (`PTYMaster`, `ProcessKiller`,
//!   `PTYInputTransmitter`, task handles) remain `Arc`/sender values inside the
//!   DTO; snapshots share them by reference count and callers clone them out of
//!   a snapshot read before performing I/O.

pub mod Command;

pub mod Handle;

pub mod Snapshot;

pub mod StartOutcome;

pub mod TerminalRegistryReactor;

#[cfg(test)]
mod Test;
