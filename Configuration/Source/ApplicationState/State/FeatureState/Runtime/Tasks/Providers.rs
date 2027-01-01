//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Providers: Providers

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Returns every registered task provider as `{ handle, type }`.
	pub fn Providers(&self) -> Vec<Value> {
		self.TaskProviders
			.range_cloned::<u64, _>(..)
			.map(|(_, Provider)| Provider)
			.collect()
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Returns every registered task provider as `{ handle, type }`.
	///
	/// # Reactor mode
	///
	/// Borrows the latest immutable snapshot synchronously with no mutex and
	/// returns providers in ascending handle order.
	pub fn Providers(&self) -> Vec<Value> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.TaskProviders
				.range_cloned::<u64, _>(..)
				.map(|(_, Provider)| Provider)
				.collect()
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
