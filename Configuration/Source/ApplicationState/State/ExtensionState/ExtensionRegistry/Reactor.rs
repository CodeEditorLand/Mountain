//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor: per-area registry reactors
//!
//! ## Contract
//!
//! - `CommandRegistryCommand::CommandRegistryCommand`: typed `RegisterCommand`
//!   and `UnregisterCommand` commands for the command map, each carrying a
//!   one-shot reply that completes after the new snapshot is published.
//! - `CommandRegistryReactor::CommandRegistryReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the command map after start.
//!   Because `CommandHandler<Wry>` is `Clone`, every write builds a new
//!   `BBTreeMap` and publishes it as an immutable `Arc` snapshot; readers never
//!   see a map mutate under them.
//! - `CommandRegistryHandle::CommandRegistryHandle`: cheaply cloneable handle
//!   exposing synchronous snapshot reads (`With`, `scan`, `read`, mirroring
//!   `BBTreeMap`) and asynchronous typed writes.
//! - `StateCommand::StateCommand`: typed scan-path, enabled-API and
//!   `NextProviderHandle` commands for the state reactor.
//! - `StateReactor::StateReactor`: typed `Reactor::Actor::Reactor` that solely
//!   owns the scan-path vector, the enabled proposed-API map and the provider
//!   handle counter, publishing a new immutable
//!   `Arc<RegistrySnapshot::RegistrySnapshot>` after every state write.
//! - `StateHandle::StateHandle`: cheaply cloneable handle reading the latest
//!   snapshot from `Reactor::Latest` with no mutex and sending typed writes to
//!   the owning actor.
//! - Both `new` constructors only create empty `Latest` snapshots and a
//!   `tokio::sync::OnceCell`; neither spawns a task, so they are valid outside
//!   a Tokio runtime. Each actor starts lazily once, on the first async write
//!   through its handle, and its initial state is that handle's snapshot at
//!   start time.
//!
//! ## Limits
//!
//! - Each reactor owns at most one actor task; dropping every handle closes
//!   that actor's mailbox and ends its task.
//! - Command writes copy the current handler map before inserting or removing
//!   one entry, so registration cost grows with the number of registered
//!   commands.
//! - The provider-handle counter is actor state only; it is returned by the
//!   `NextProviderHandle` reply rather than published in the snapshot.

pub mod CommandRegistryCommand;

pub mod CommandRegistryHandle;

pub mod CommandRegistryReactor;

pub mod RegistrySnapshot;

pub mod StateCommand;

pub mod StateHandle;

pub mod StateReactor;

#[cfg(all(test, feature = "ReactorRegistry"))]
mod Test;
