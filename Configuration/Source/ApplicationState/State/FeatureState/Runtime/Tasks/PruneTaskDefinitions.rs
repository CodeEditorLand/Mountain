//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::PruneTaskDefinitions: PruneTaskDefinitions

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::MaxRetainedDefinitions::Const as MaxRetainedDefinitions;

impl Struct {
	/// Evicts the oldest non-active task definitions beyond
	/// `MaxRetainedDefinitions`.
	pub(super) fn PruneTaskDefinitions(&self) {
		let Ids:Vec<u64> = self
			.TaskDefinitions
			.range_cloned::<u64, _>(..)
			.map(|(ID, _)| ID)
			.collect();

		if Ids.len() <= MaxRetainedDefinitions {
			return;
		}

		let mut Excess = Ids.len() - MaxRetainedDefinitions;

		for ID in Ids {
			if Excess == 0 {
				break;
			}

			let Active = self
				.ActiveExecutions
				.read(&ID, |_, Entry| {
					Entry.get("state").and_then(Value::as_str) != Some("ended")
				})
				.unwrap_or(false);

			if !Active {
				self.TaskDefinitions.remove(&ID);

				Excess -= 1;
			}
		}
	}
}
