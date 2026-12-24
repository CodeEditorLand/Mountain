//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::PruneEndedExecutions: PruneEndedExecutions

impl Struct {
	/// Evicts the oldest ended executions beyond `MaxRetainedExecutions` and
	/// drops their stored task definitions. Active entries are never evicted.
	pub(crate) fn PruneEndedExecutions(&self) {
		let Ended:Vec<u64> = self
			.ActiveExecutions
			.range_cloned::<u64, _>(..)
			.filter(|(_, Entry)| {
				Entry.get("state").and_then(Value::as_str) == Some("ended")
			})
			.map(|(ID, _)| ID)
			.collect();

		if Ended.len() <= MaxRetainedExecutions {
			return;
		}

		let Excess = Ended.len() - MaxRetainedExecutions;

		for ID in Ended.into_iter().take(Excess) {
			self.ActiveExecutions.remove(&ID);

			self.TaskDefinitions.remove(&ID);
		}
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::MaxRetainedExecutions::Const as MaxRetainedExecutions;
