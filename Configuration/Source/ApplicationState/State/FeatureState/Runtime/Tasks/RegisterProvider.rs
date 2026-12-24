//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::RegisterProvider: RegisterProvider

impl Struct {
	/// Registers an extHost task provider handle and its task type.
	pub fn RegisterProvider(&self, handle:u32, task_type:&str) {
		let _ = self.TaskProviders.insert(
			u64::from(handle),
			serde_json::json!({
				"handle": handle,
				"type": task_type,
			}),
		);

		dev_log!(
			"task",
			"[TaskExecutionState] Task provider registered handle={} type={}",
			handle,
			task_type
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
