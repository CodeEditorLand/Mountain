//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::ProviderHandleForType: ProviderHandleForType

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Returns the handle registered for `task_type`, if any.
	pub fn ProviderHandleForType(&self, task_type:&str) -> Option<u32> {
		self.TaskProviders.range_cloned::<u64, _>(..).find_map(
			|(_, Provider)| {
				if Provider.get("type").and_then(Value::as_str)

					== Some(task_type)

				{
					Provider
						.get("handle")
						.and_then(Value::as_u64)
						.map(|Handle| Handle as u32)
				} else {
					None
				}
			},
		)
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Returns the handle registered for `task_type`, if any.
	///
	/// # Reactor mode
	///
	/// Borrows the latest immutable snapshot synchronously with no mutex and
	/// scans providers in ascending handle order.
	pub fn ProviderHandleForType(&self, task_type:&str) -> Option<u32> {
		self.Reactor.Read(|Snapshot| {
			Snapshot.TaskProviders.range_cloned::<u64, _>(..).find_map(
				|(_, Provider)| {
					if Provider.get("type").and_then(Value::as_str)

						== Some(task_type)

					{
						Provider
							.get("handle")
							.and_then(Value::as_u64)
							.map(|Handle| Handle as u32)
					} else {
						None
					}
				},
			)
		})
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
