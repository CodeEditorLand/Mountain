//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::RememberTaskSignature: RememberTaskSignature

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {
	/// Remembers the id minted for a canonical task signature.
	pub fn RememberTaskSignature(&self, signature: String, id: u64) {
		let _ = self.TaskSignatures.insert(signature, id);

		let Keys: Vec<String> = self
			.TaskSignatures
			.range_cloned::<String, _>(..)
			.map(|(Signature, _)| Signature)
			.collect();

		if Keys.len() > MaxRetainedSignatures {
			let Excess = Keys.len() - MaxRetainedSignatures;

			for Signature in Keys.into_iter().take(Excess) {
				self.TaskSignatures.remove(&Signature);
			}
		}
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {
	/// Remembers the id minted for a canonical task signature.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed
	/// `RememberTaskSignature` command to the task reactor and awaits the
	/// reply sent after the new snapshot is published. The actor applies the
	/// same lexicographic eviction beyond `MaxRetainedSignatures`.
	pub async fn RememberTaskSignature(&self, signature: String, id: u64) {
		self.Reactor.RememberTaskSignature(signature, id).await;
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::{
		MaxRetainedSignatures::Const as MaxRetainedSignatures,
		RuntimeTasksRow,
	},
	dev_log,
};
