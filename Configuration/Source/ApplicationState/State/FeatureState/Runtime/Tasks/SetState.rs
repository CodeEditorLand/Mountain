//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::SetState: SetState

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {
	/// Updates the `state` field of an existing execution.
	pub fn SetState(&self, id: u64, state: &str) {
		let _ = self.ActiveExecutions.update(&id, |_, Entry| {
			if let Some(Object) = Entry.as_object_mut() {
				Object.insert(
					"state".to_string(),
					serde_json::json!(state.to_string()),
				);
			}
		});
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {
	/// Updates the `state` field of an existing execution.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed `SetState`
	/// command to the task reactor and awaits the reply sent after the new
	/// snapshot is published. An absent run-ID or a non-object entry is left
	/// unchanged.
	pub async fn SetState(&self, id: u64, state: &str) {
		self.Reactor.SetState(id, state).await;
	}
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
