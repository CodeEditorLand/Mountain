//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::ProviderHandleForType: ProviderHandleForType

impl Struct {
	/// Returns the handle registered for `task_type`, if any.
	pub fn ProviderHandleForType(&self, task_type:&str) -> Option<u32> {
		self.TaskProviders.range_cloned::<u64, _>(..).find_map(
			|(_, Provider)| {
				let Type = Provider.get("type").and_then(Value::as_str);

				if Type == Some(task_type) {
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

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
