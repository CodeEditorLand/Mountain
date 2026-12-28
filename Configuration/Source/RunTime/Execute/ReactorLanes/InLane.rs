//! # LibraryMountain::RunTime::Execute::ReactorLanes::InLane: is this a lane task?
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when the current task is executing inside an admitted
//!   `Hosted::Execution` lane task or blocking closure.
//! - `Scope(Operation)` runs an async operation with the in-lane marker set;
//!   `Blocking_Scope(Work)` does the same for a blocking closure.
//! - The marker is owned by `Hosted::Execution::InLane` and re-exported here;
//!   Mountain keeps no second task-local.
//!
//! ## Limits
//!
//! - The async marker is a Tokio task-local: it does not propagate to tasks
//!   spawned from inside a lane task, and `Fn()` is false outside any lane
//!   task.
//! - The blocking marker is a thread-local on the blocking worker.

pub use Hosted::Execution::InLane::{Blocking_Scope, Fn, Scope};
