//! # LibraryMountain::RunTime::Execute::ReactorLanes: bounded direct-spawn execution lanes
//!
//! ## Contract
//!
//! - Opt-in slice behind `ReactorLanes`: awaiting effect and IPC work is
//!   admitted through one of three typed lanes (`Interactive`, `Normal`,
//!   `Background`) owned by `Hosted::Execution`; each lane owns its bounded
//!   admission semaphore, in-flight gauge and counters there.
//! - `Submit::Fn(Lane, Future)` awaits an `OwnedSemaphorePermit` from that
//!   lane's semaphore through the shared owner, then spawns the future directly
//!   with `tokio::spawn`; the permit is held for the whole task and drops when
//!   the task completes, panics or is dropped.
//! - MUST keep the typed future unboxed: no `Box<dyn Future>` queue and no Echo
//!   worker hop on the admitting path.
//! - `Handle` tracks admitted tasks in the shared owner's in-flight gauge and
//!   updates per-lane metrics on completion, panic or drop.
//! - `Hosted::Execution::InLane::Fn()` reports whether the current task is an
//!   admitted lane task; every spawned operation runs inside
//!   `Hosted::Execution::InLane::Scope`. `Run` uses this to apply nested
//!   effects inline, mirroring Echo's `InWorker` rule so nested work cannot
//!   exhaust the lane its caller already holds.
//! - Lane priority is admission ordering only: a lane gates how many awaiting
//!   tasks of that class may run at once. Tokio schedules all continuations;
//!   this module is not a work-stealing scheduler and never reorders polls.
//! - This directory is a thin Mountain adapter: `Lane::ReactorLanesLaneEnum`
//!   maps Echo and Common priorities to
//!   `Hosted::Execution::Lane::ReactorLanesLaneEnum`; `Capacity`, `Handle`,
//!   `Global` and `Submit` delegate to the one owner, and callers import
//!   `Hosted::Execution::{InLane, Metrics}` directly.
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

pub mod Lane;

pub mod Submit;

#[cfg(all(test, feature = "ReactorLanes"))]
mod Test;
