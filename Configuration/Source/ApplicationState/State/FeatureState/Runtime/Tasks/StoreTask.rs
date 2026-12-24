//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::StoreTask: StoreTask

impl Struct {
	/// Stores a fetched or resolved task DTO under its run-ID.
	pub fn StoreTask(&self, id:u64, definition:Value) {
		let _ = self.TaskDefinitions.insert(id, definition);

		self.PruneTaskDefinitions();
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
