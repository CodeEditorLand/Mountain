//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Providers: Providers

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;

impl Struct {
	/// Returns every registered task provider as `{ handle, type }`.
	pub fn Providers(&self) -> Vec<Value> {
		self.TaskProviders
			.range_cloned::<u32, _>(..)
			.map(|(_, Provider)| Provider)
			.collect()
	}
}
