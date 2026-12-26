//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor: lifecycle reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed write commands accepted by the lifecycle
//!   reactor. `SetPhase` advances monotonically and replies after the new
//!   snapshot is published and `PhaseNotify` waiters are woken; `Advance` does
//!   the same and replies with the applied `Transition` (previous and current
//!   phase), or `None` when the requested phase did not move forward.
//! - `Snapshot::Snapshot`: immutable read-visible state holding the current
//!   phase. Every forward transition publishes a new `Arc<Snapshot>` to
//!   `Reactor::Latest`; a published snapshot is never mutated.
//! - `Transition::Transition`: the applied `(previous, current)` pair returned
//!   by `Advance`; never produced for a lower or equal phase.
//! - `LifecycleReactor::LifecycleReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the current phase after start, applies the monotonic guard,
//!   publishes the new snapshot, wakes `PhaseNotify` waiters and logs the
//!   advance.
//! - `Handle::Handle`: cheaply cloneable handle exposing synchronous snapshot
//!   reads (`Phase`, `Read`, `Snapshot`) and asynchronous typed writes
//!   (`SetPhase`, `Advance`). `new` only creates a `Latest` snapshot seeded
//!   with `Starting`, an `Arc<Notify>` and a `tokio::sync::OnceCell`; it spawns
//!   no task, so it is valid outside a Tokio runtime. The actor starts lazily
//!   once, on the first async write through the handle, and its initial phase
//!   is the handle's snapshot at start time.
//!
//! ## Limits
//!
//! - The reactor owns at most one actor task; dropping every handle closes its
//!   mailbox and ends the task.
//! - Writes are serialized through the actor mailbox, so concurrent advances
//!   never regress: once a phase is published, no lower or equal phase can
//!   replace it.
//! - `PhaseNotify` uses `notify_waiters` (no stored permit); waiters that
//!   register after a transition must re-check `GetPhase`.
//! - If the actor is closed, writes are skipped and `Advance` returns `None`;
//!   the failure is logged.

pub mod Command;

pub mod Snapshot;

pub mod Transition;

pub mod LifecycleReactor;

pub mod Handle;

#[cfg(test)]
mod Test;
