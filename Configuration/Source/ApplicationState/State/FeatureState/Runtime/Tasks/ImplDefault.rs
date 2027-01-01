//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorTasks"))]
impl Default for RuntimeTasksRow {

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

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

/// `ReactorTasks` mode: the handle starts with an empty snapshot. No task is
/// spawned here, so `default()` stays valid outside a Tokio runtime; the
/// actor starts lazily on the first async write through the handle.
#[cfg(feature = "ReactorTasks")]
impl Default for RuntimeTasksRow {

	fn default() -> Self {
		dev_log!(
			"task",

			"[TaskExecutionState] Initializing default task execution state..."
		);

		Self {
			Reactor:super::Reactor::TasksHandle::TasksHandle::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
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
	ApplicationState::State::FeatureState::Runtime::Tasks::RuntimeTasksRow,
	dev_log,
};
