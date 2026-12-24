//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::SetState: SetState

impl Struct {
	/// Updates the `state` field of an existing execution.
	pub fn SetState(&self, id:u64, state:&str) {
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

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
