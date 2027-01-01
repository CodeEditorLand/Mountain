//! # LibraryMountain::RunTime::Execute::ReactorLanes::Submit: global lane submission
//!
//! ## Contract
//!
//! - `Fn(Lane, Operation)` awaits admission on the process-wide owner's `Lane`
//!   and returns the `JoinHandle` of the directly spawned Tokio task.
//! - MUST NOT clone or touch an Echo `Scheduler` and MUST NOT box `Operation`.
//!
//! ## Limits
//!
//! - Waits for admission in the caller's task; see
//!   `Hosted::Execution::Handle::Submit`.

/// Awaits admission on the process-wide `Lane` and spawns `Operation` directly.
pub async fn Fn<F>(Lane: Lane, Operation: F) -> JoinHandle<F::Output>
where
	F: Future + Send + 'static,
	F::Output: Send + 'static, {
	Global::Fn().Submit(Lane, Operation).await
}

use std::future::Future;

use tokio::task::JoinHandle;

use super::{Global, Lane::ReactorLanesLaneEnum as Lane};
