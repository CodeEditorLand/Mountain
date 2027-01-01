//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::NextID: NextID

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Reserves the next unique run-ID (atomic fetch-add).
	pub fn NextID(&self) -> u64 {
		self.NextExecutionID.fetch_add(1, AtomicOrdering::Relaxed)
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Reserves the next unique run-ID.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed `NextID`
	/// command to the task reactor, which owns the counter, increments it with
	/// wrapping arithmetic and replies with the pre-increment value. The
	/// default mode signature is the synchronous relaxed atomic fetch-add.
	pub async fn NextID(&self) -> u64 { self.Reactor.NextID().await }
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::RuntimeTasksRow,
	dev_log,
};
