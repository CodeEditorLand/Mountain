//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::TaskIDForSignature: TaskIDForSignature

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Returns the id remembered for a canonical task signature.
	pub fn TaskIDForSignature(&self, signature:&str) -> Option<u64> {
		self.TaskSignatures.read(signature, |_, ID| *ID)
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Returns the id remembered for a canonical task signature.
	///
	/// # Reactor mode
	///
	/// Borrows the latest immutable snapshot synchronously with no mutex.
	pub fn TaskIDForSignature(&self, signature:&str) -> Option<u64> {
		self.Reactor.Read(|Snapshot| {
			Snapshot.TaskSignatures.read(signature, |_, ID| *ID)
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
