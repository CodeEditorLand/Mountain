//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::GetTask: GetTask

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;

impl Struct {
	/// Returns the stored task DTO for a run-ID.
	pub fn GetTask(&self, id:u64) -> Option<Value> {
		self.TaskDefinitions.read(&id, |_, Definition| Definition.clone())
	}
}
