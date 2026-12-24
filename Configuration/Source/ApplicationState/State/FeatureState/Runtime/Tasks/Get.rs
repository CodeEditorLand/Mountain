//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Get: Get

impl Struct {
	/// Returns the stored definition for a run-ID, or `None` if not found.
	pub fn Get(&self, id:u64) -> Option<Value> {
		self.ActiveExecutions.read(&id, |_, Definition| Definition.clone())
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
