//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::HasProviders: HasProviders

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Returns whether at least one task provider is registered.
	pub fn HasProviders(&self) -> bool {
		self.TaskProviders.range_cloned::<u64, _>(..).next().is_some()
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Returns whether at least one task provider is registered.
	///
	/// # Reactor mode
	///
	/// Borrows the latest immutable snapshot synchronously with no mutex.
	pub fn HasProviders(&self) -> bool {
		self.Reactor.Read(|Snapshot| {
			Snapshot.TaskProviders.range_cloned::<u64, _>(..).next().is_some()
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
