//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor: per-aggregate task registry reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed `NextID`, `Insert`, `Remove`, `Finish`,
//!   `SetState`, `StoreTask`, `RegisterProvider`, `UnregisterProvider`,
//!   `RememberTaskSignature`, `PruneEndedExecutions` and `PruneTaskDefinitions`
//!   commands, each carrying a one-shot reply that completes after the new
//!   snapshot is published (or after the counter value is reserved).
//! - `TasksSnapshot::TasksSnapshot`: immutable read-visible state holding the
//!   four `Arc<BBTreeMap<...>>` maps. Every write copies only the maps it
//!   changes into fresh maps, so a published snapshot is never mutated.
//! - `TasksReactor::TasksReactor`: typed `Reactor::Actor::Reactor` that solely
//!   owns the execution, definition, provider and signature maps and the run-ID
//!   counter after start, applying the same retention eviction rules as the
//!   default state.
//! - `TasksHandle::TasksHandle`: cheaply cloneable handle exposing synchronous
//!   snapshot reads (`Read`, `Snapshot`) and asynchronous typed writes.
//! - `new` only creates an empty `Latest` snapshot and a
//!   `tokio::sync::OnceCell`; it spawns no task, so it is valid outside a Tokio
//!   runtime. The actor starts lazily once, on the first async write through
//!   the handle, and its initial state is that handle's snapshot at start time.
//!
//! ## Limits
//!
//! - The reactor owns at most one actor task; dropping every handle closes its
//!   mailbox and ends the task.
//! - Each write copies the mutated map before publishing, so write cost grows
//!   with the number of retained entries.
//! - The run-ID counter is actor state only; it is returned by the `NextID`
//!   reply rather than published in the snapshot.
//! - If the actor is closed, `NextID` returns `0` and other writes are skipped;
//!   the failure is logged.

pub mod Command;

pub mod TasksHandle;

pub mod TasksReactor;

pub mod TasksSnapshot;

#[cfg(all(test, feature = "ReactorTasks"))]
mod Test;
