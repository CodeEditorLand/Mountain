//! # LibraryMountain::RunTime::Execute::ReactorLanes::InLane: is this a lane task?
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when the current task is executing inside an admitted
//!   ReactorLanes task spawned by `Handle::Submit`.
//! - `Scope(Operation)` runs `Operation` with the marker set; every spawned
//!   lane operation is wrapped in it.
//!
//! ## Limits
//!
//! - The marker is a Tokio task-local: it does not propagate to tasks spawned
//!   from inside a lane task, and `Fn()` is false outside any lane task.

tokio::task_local! {
	static INSIDE_LANE:();
}

/// True when the current task is executing inside an admitted lane task.
pub fn Fn() -> bool { INSIDE_LANE.try_with(|_| ()).is_ok() }

/// Runs `Operation` with the in-lane marker set.
pub async fn Scope<F:Future>(Operation:F) -> F::Output {

	INSIDE_LANE.scope((), Operation).await
}

use std::future::Future;
