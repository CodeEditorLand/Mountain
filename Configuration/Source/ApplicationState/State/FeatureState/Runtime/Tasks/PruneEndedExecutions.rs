//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::PruneEndedExecutions: PruneEndedExecutions

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Evicts the oldest ended executions beyond `MaxRetainedExecutions` and
	/// drops their stored task definitions. Active entries are never evicted.
	pub(crate) fn PruneEndedExecutions(&self) {
		let Ended:Vec<u64> = self
			.ActiveExecutions
			.range_cloned::<u64, _>(..)
			.filter(|(_, Entry)| {
				Entry.get("state").and_then(Value::as_str) == Some("ended")
			})
			.map(|(ID, _)| ID)
			.collect();

		if Ended.len() <= MaxRetainedExecutions {
			return;
		}

		let Excess = Ended.len() - MaxRetainedExecutions;

		for ID in Ended.into_iter().take(Excess) {
			self.ActiveExecutions.remove(&ID);

			self.TaskDefinitions.remove(&ID);
		}
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Evicts the oldest ended executions beyond `MaxRetainedExecutions` and
	/// drops their stored task definitions. Active entries are never evicted.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed
	/// `PruneEndedExecutions` command to the task reactor and awaits the reply
	/// sent after any new snapshot is published.
	pub(crate) async fn PruneEndedExecutions(&self) {
		self.Reactor.PruneEndedExecutions().await;
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::{
		MaxRetainedExecutions::Const as MaxRetainedExecutions,
		RuntimeTasksRow,
	},
	dev_log,
};
