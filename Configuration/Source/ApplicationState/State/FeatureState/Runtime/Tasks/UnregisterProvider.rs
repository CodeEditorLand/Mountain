//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::UnregisterProvider: UnregisterProvider

impl Struct {
	/// Removes an extHost task provider handle.
	pub fn UnregisterProvider(&self, handle:u32) {
		self.TaskProviders.remove(&u64::from(handle));

		dev_log!(
			"task",
			"[TaskExecutionState] Task provider unregistered handle={}",
			handle
		);
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
