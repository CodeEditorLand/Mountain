//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::NextID: NextID

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;

impl Struct {
	/// Reserves the next unique run-ID (atomic fetch-add).
	pub fn NextID(&self) -> u64 {
		self.NextExecutionID.fetch_add(1, AtomicOrdering::Relaxed)
	}
}
