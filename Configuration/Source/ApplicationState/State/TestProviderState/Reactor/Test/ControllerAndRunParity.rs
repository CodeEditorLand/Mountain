//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Test::ControllerAndRunParity: ControllerAndRunParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Handle = Handle::new();

		// Controllers: insert, replace by identifier, remove absent no-op.
		Handle
			.InsertController(
				"alpha".to_string(),

				Controller("alpha", "Alpha", Some("cocoon-main")),
			)
			.await;

		Handle
			.InsertController(
				"beta".to_string(),

				Controller("beta", "Beta", Some("cocoon-main")),
			)
			.await;

		assert_eq!(Handle.Controllers().len(), 2);

		Handle
			.InsertController(
				"alpha".to_string(),

				Controller("alpha", "Alpha Reloaded", Some("cocoon-two")),
			)
			.await;

		assert_eq!(
			Handle.Controllers().len(),

			2,

			"replacing an existing controller must not add a second entry"
		);

		assert_eq!(
			Handle.Controller("alpha").map(|Controller| {
				(
					Controller.Label,

					Controller.SideCarIdentifier,

					Controller.IsActive,
				)
			}),

			Some((
				"Alpha Reloaded".to_string(),

				Some("cocoon-two".to_string()),

				true
			))
		);

		Handle.RemoveController("missing").await;

		assert_eq!(Handle.Controllers().len(), 2);

		// Runs: insert three, remove one controller without touching its runs.
		Handle.InsertRun("run-a1".to_string(), Run("run-a1", "alpha")).await;

		Handle.InsertRun("run-a2".to_string(), Run("run-a2", "alpha")).await;

		Handle.InsertRun("run-b1".to_string(), Run("run-b1", "beta")).await;

		assert_eq!(Handle.ActiveRuns().len(), 3);

		Handle.RemoveController("beta").await;

		assert!(!Handle.ContainsController("beta"));

		assert_eq!(
			Handle.ActiveRuns().len(),

			3,

			"removing a controller alone leaves its runs intact"
		);

		// Unregister removes the controller and every run it owns, leaving
		// other controllers' runs untouched.
		Handle.UnregisterController("alpha").await;

		assert!(!Handle.ContainsController("alpha"));

		assert_eq!(Handle.ActiveRuns().len(), 1);

		assert!(Handle.Run("run-b1").is_some());

		assert!(Handle.Run("run-a1").is_none());

		assert!(Handle.Run("run-a2").is_none());

		// Unknown run mutations report `false` and publish no new snapshot.
		let BeforeMissing = Handle.Snapshot();

		assert!(
			!Handle
				.UpdateRunStatus("missing", TestRunStatus::Enum::Running)
				.await
		);

		assert!(
			!Handle
				.StoreTestResults(
					"missing",

					vec![ResultRecord("test-x", TestRunStatus::Enum::Passed)],
				)
				.await
		);

		assert!(Arc::ptr_eq(&BeforeMissing, &Handle.Snapshot()));

		// Status update and result storage on an existing run.
		assert!(
			Handle
				.UpdateRunStatus("run-b1", TestRunStatus::Enum::Running)
				.await
		);

		assert_eq!(
			Handle.Run("run-b1").map(|Run| Run.Status),

			Some(TestRunStatus::Enum::Running)
		);

		assert!(
			Handle
				.StoreTestResults(
					"run-b1",

					vec![
						ResultRecord("test-1", TestRunStatus::Enum::Passed),

						ResultRecord("test-2", TestRunStatus::Enum::Failed),
					],
				)
				.await
		);

		let Stored = Handle.Run("run-b1").expect("run-b1");

		assert_eq!(Stored.Results.len(), 2);

		assert_eq!(
			Stored.Results.get("test-1").map(|Result| Result.Status),

			Some(TestRunStatus::Enum::Passed)
		);

		assert_eq!(
			Stored.Results.get("test-2").map(|Result| Result.Status),

			Some(TestRunStatus::Enum::Failed)
		);

		// Storing a result with an existing test identifier replaces it and
		// keeps sibling results.
		assert!(
			Handle
				.StoreTestResults(
					"run-b1",

					vec![ResultRecord("test-1", TestRunStatus::Enum::Errored)],
				)
				.await
		);

		let Replaced = Handle.Run("run-b1").expect("run-b1");

		assert_eq!(Replaced.Results.len(), 2);

		assert_eq!(
			Replaced.Results.get("test-1").map(|Result| Result.Status),

			Some(TestRunStatus::Enum::Errored)
		);

		assert_eq!(
			Replaced.Results.get("test-2").map(|Result| Result.Status),

			Some(TestRunStatus::Enum::Failed)
		);

		// Storing an empty result list on an existing run is a no-op success.
		assert!(Handle.StoreTestResults("run-b1", Vec::new()).await);

		assert_eq!(Handle.Run("run-b1").map(|Run| Run.Results.len()), Some(2));

		// Run-status derivation parity with `CalculateRunStatus`: empty results
		// are Passed, Errored wins over Failed, Failed wins over Passed.
		assert_eq!(DeriveRunStatus(&Stored), TestRunStatus::Enum::Failed);

		assert_eq!(DeriveRunStatus(&Replaced), TestRunStatus::Enum::Errored);

		let EmptyRun = TestRun::Struct {
			RunIdentifier:"run-empty".to_string(),
			ControllerIdentifier:"alpha".to_string(),
			Status:TestRunStatus::Enum::Queued,
			StartedAt:Instant::now(),
			Results:HashMap::new(),
		};

		assert_eq!(DeriveRunStatus(&EmptyRun), TestRunStatus::Enum::Passed);

		let PassedRun = TestRun::Struct {
			RunIdentifier:"run-passed".to_string(),
			ControllerIdentifier:"alpha".to_string(),
			Status:TestRunStatus::Enum::Queued,
			StartedAt:Instant::now(),
			Results:HashMap::from([(
				"test-ok".to_string(),

				ResultRecord("test-ok", TestRunStatus::Enum::Passed),
			)]),
		};

		assert_eq!(DeriveRunStatus(&PassedRun), TestRunStatus::Enum::Passed);

		// Inserting an existing run identifier replaces the whole record.
		Handle.InsertRun("run-b1".to_string(), Run("run-b1", "beta")).await;

		let Reinserted = Handle.Run("run-b1").expect("run-b1");

		assert_eq!(Reinserted.Status, TestRunStatus::Enum::Queued);

		assert!(Reinserted.Results.is_empty());

		assert_eq!(Handle.ActiveRuns().len(), 1);

		Handle.RemoveRun("run-b1").await;

		assert!(Handle.ActiveRuns().is_empty());
	});
}

fn DeriveRunStatus(Run:&TestRun::Struct) -> TestRunStatus::Enum {

	if Run.Results.is_empty() {
		TestRunStatus::Enum::Passed
	} else {
		let HasFailed = Run
			.Results
			.values()
			.any(|R| R.Status == TestRunStatus::Enum::Failed);

		if Run
			.Results
			.values()
			.any(|R| R.Status == TestRunStatus::Enum::Errored)

		{
			TestRunStatus::Enum::Errored
		} else if HasFailed {
			TestRunStatus::Enum::Failed
		} else {
			TestRunStatus::Enum::Passed
		}
	}
}

use std::{collections::HashMap, sync::Arc, time::Instant};

use crate::{
	ApplicationState::State::TestProviderState::Reactor::{
		Handle::Handle,
		TestHelpers::{Controller, ResultRecord, Run},
	},
	Environment::TestProvider::{TestRun, TestRunStatus},
};
