//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor: typed sync reactors
//!
//! ## Contract
//!
//! - Four typed `Reactor::Actor::Reactor` aggregates replace the four
//!   `Arc<Mutex<...>>` holders under `ReactorWindSync`: `DocumentSync` owns
//!   `DocumentSynchronization`, `UiState` owns `UIStateSynchronization`,
//!   `RealtimeUpdates` owns `RealTimeUpdateManager`, and `PerformanceStats`
//!   owns `PerformanceStats`.
//! - Every mutation is a typed command handled by the owning actor. Each actor
//!   swaps in a new immutable `Arc<...>` snapshot and publishes it to
//!   `Reactor::Latest` before replying, so snapshot readers never block on a
//!   mutex.
//! - Each `Handle::new` builds the default empty aggregate snapshot without
//!   spawning a task, so `WindAdvancedSync::new` is valid outside a Tokio
//!   runtime. The actor starts lazily once, on the first command, through a
//!   shared `tokio::sync::OnceCell`.
//! - Periodic tasks send typed tick commands (`SyncTick`, `Tick`) instead of
//!   locking state; environment emit gates are read once per task.
//!
//! ## Limits
//!
//! - At most one actor task per aggregate handle; dropping every handle closes
//!   the mailbox and ends the task.
//! - Snapshots are whole-aggregate immutable values: a write publishes a new
//!   `Arc` rather than mutating readers' snapshots.
//! - Pure queries borrow the latest snapshot; the read-modify-write queue drain
//!   (`TakePendingUpdates`) is a command so the drain is serialized by the
//!   actor.

pub mod DocumentSync;

pub mod UiState;

pub mod RealtimeUpdates;

pub mod PerformanceStats;

#[cfg(test)]
mod Test;
