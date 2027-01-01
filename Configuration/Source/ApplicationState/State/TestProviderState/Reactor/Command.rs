//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Command: Command

use tokio::sync::oneshot;

use crate::Environment::TestProvider::{
	TestControllerState,
	TestResult,
	TestRun,
	TestRunStatus,
};

/// Typed commands accepted by the test-provider reactor.
pub enum Command {
	/// Inserts or replaces a registered test controller.
	InsertController {
		/// Controller identifier key.
		ControllerID: String,

		/// Controller registration record to store.
		Controller: TestControllerState::TestProviderTestControllerState,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes a registered test controller by identifier.
	RemoveController {
		/// Controller identifier key to remove.
		ControllerID: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes a registered test controller and every active run owned by it.
	UnregisterController {
		/// Controller identifier whose registration and runs are removed.
		ControllerID: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Inserts or replaces an active test run.
	InsertRun {
		/// Run identifier key.
		RunIdentifier: String,

		/// Run record to store.
		Run: TestRun::TestProviderTestRun,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes an active test run by identifier.
	RemoveRun {
		/// Run identifier key to remove.
		RunIdentifier: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Sets the status of an existing active run.
	UpdateRunStatus {
		/// Run identifier key.
		RunIdentifier: String,

		/// Replacement lifecycle status.
		Status: TestRunStatus::TestProviderTestRunStatusEnumType,

		/// Replies `true` when the run existed and was updated, `false` when
		/// the run identifier is unknown.
		reply: oneshot::Sender<bool>,
	},

	/// Inserts per-test results into an existing active run, keyed by test
	/// identifier.
	StoreTestResults {
		/// Run identifier key.
		RunIdentifier: String,

		/// Per-test results to merge into the run's result map.
		Results: Vec<TestResult::TestProviderTestResultRowType>,

		/// Replies `true` when the run existed and results were stored,
		/// `false` when the run identifier is unknown.
		reply: oneshot::Sender<bool>,
	},
}
