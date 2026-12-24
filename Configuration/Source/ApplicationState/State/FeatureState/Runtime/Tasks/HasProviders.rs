//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::HasProviders: HasProviders

impl Struct {
	/// Returns whether at least one task provider is registered.
	pub fn HasProviders(&self) -> bool {
		self.TaskProviders.range_cloned::<u32, _>(..).next().is_some()
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
