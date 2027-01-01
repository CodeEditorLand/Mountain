//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::PruneTaskDefinitions: PruneTaskDefinitions

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Evicts the oldest non-active task definitions beyond
	/// `MaxRetainedDefinitions`.
	pub(crate) fn PruneTaskDefinitions(&self) {
		let IDs:Vec<u64> = self
			.TaskDefinitions
			.range_cloned::<u64, _>(..)
			.map(|(ID, _)| ID)
			.collect();

		if IDs.len() <= MaxRetainedDefinitions {
			return;
		}

		let mut Excess = IDs.len() - MaxRetainedDefinitions;

		for ID in IDs {
			if Excess == 0 {
				break;
			}

			let Active = self
				.ActiveExecutions
				.read(&ID, |_, Entry| {
					Entry.get("state").and_then(Value::as_str) != Some("ended")
				})
				.unwrap_or(false);

			if !Active {
				self.TaskDefinitions.remove(&ID);

				Excess -= 1;
			}
		}
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Evicts the oldest non-active task definitions beyond
	/// `MaxRetainedDefinitions`.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed
	/// `PruneTaskDefinitions` command to the task reactor and awaits the reply
	/// sent after any new snapshot is published.
	pub(crate) async fn PruneTaskDefinitions(&self) {
		self.Reactor.PruneTaskDefinitions().await;
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::{
		MaxRetainedDefinitions::Const as MaxRetainedDefinitions,
		RuntimeTasksRow,
	},
	dev_log,
};
