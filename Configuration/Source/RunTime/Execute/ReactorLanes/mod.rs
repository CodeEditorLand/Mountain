//! # LibraryMountain::RunTime::Execute::ReactorLanes: bounded direct-spawn execution lanes
//!
//! ## Contract
//!
//! - Opt-in slice behind `ReactorLanes`: awaiting effect and IPC work is
//!   admitted through one of three typed lanes (`Interactive`, `Normal`,
//!   `Background`), each owning its own bounded admission semaphore
//!   (`Capacity::Interactive` 64, `Capacity::Normal` 128,
//!   `Capacity::Background` 32; positive `usize` environment overrides are read
//!   when a handle is created).
//! - `Submit::Fn(Lane, Future)` MUST await an `OwnedSemaphorePermit` from that
//!   lane's semaphore, then spawn the future directly on Tokio with
//!   `tokio::spawn`; the permit is held for the whole task and drops when the
//!   task completes, panics or is dropped.
//! - MUST keep the typed future unboxed: no `Box<dyn Future>` queue and no Echo
//!   worker hop on the admitting path.
//! - `Handle::Submit` tracks each admitted task in a `Reactor::RequestSlab`
//!   under a generational key; a settle guard removes the entry and updates
//!   per-lane metrics on completion, panic or drop.
//! - `InLane::Fn()` reports whether the current task is an admitted lane task;
//!   every spawned operation runs inside `InLane::Scope`. `Run` uses this to
//!   apply nested effects inline, mirroring Echo's `InWorker` rule so nested
//!   work cannot exhaust the lane its caller already holds.
//! - Lane priority is admission ordering only: a lane gates how many awaiting
//!   tasks of that class may run at once. Tokio schedules all continuations;
//!   this module is not a work-stealing scheduler and never reorders polls.
//!
//! ## Limits
//!
//! - Admission waits in the caller's Tokio task (the awaiting `Submit` call),
//!   not in a spawned waiter: a saturated lane delays new submissions to that
//!   lane but never allocates an unbounded queue of pending tasks. Lanes are
//!   independent, so a saturated lane does not delay another lane.
//! - Does not cancel or abort admitted tasks when the caller is dropped: the
//!   spawned task keeps running and its output is discarded (for oneshot
//!   callers) or detached (for `JoinHandle` callers).
//! - `Submit` must be called inside a Tokio runtime; `tokio::spawn` panics
//!   otherwise.
//! - Capacities are fixed when a `Handle` is created; the process-wide handle
//!   reads its overrides once on first use.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod Capacity;

pub mod Global;

pub mod Handle;

pub mod InLane;

pub mod Lane;

pub mod Metrics;

pub mod Submit;

#[cfg(all(test, feature = "ReactorLanes"))]
mod Test;
