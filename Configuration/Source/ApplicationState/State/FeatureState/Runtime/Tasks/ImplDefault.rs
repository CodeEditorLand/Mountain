//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"task",
			"[TaskExecutionState] Initializing default task execution state..."
		);

		Self {
			ActiveExecutions:Arc::new(BBTreeMap::new()),

			NextExecutionID:Arc::new(AtomicU64::new(1)),

			TaskDefinitions:Arc::new(BBTreeMap::new()),

			TaskProviders:Arc::new(BBTreeMap::new()),

			TaskSignatures:Arc::new(BBTreeMap::new()),
		}
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::Struct,
	dev_log,
};
