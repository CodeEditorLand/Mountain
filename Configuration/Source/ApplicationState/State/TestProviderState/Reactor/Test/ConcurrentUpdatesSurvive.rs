//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's writes.
		let State = TestProviderState::default();

		let Handle = State.Handle.clone();

		let mut Tasks = Vec::new();

		for Index in 0..32u32 {
			let Handle = Handle.clone();

			Tasks.push(tokio::spawn(async move {
				let ControllerID = format!("ctrl{Index}");

				let RunIdentifier = format!("test-run-{Index}");

				Handle
					.InsertController(
						ControllerID.clone(),
						Controller(
							&ControllerID,
							&format!("Controller {Index}"),
							Some("cocoon-main"),
						),
					)
					.await;

				Handle
					.InsertRun(
						RunIdentifier.clone(),
						Run(&RunIdentifier, &ControllerID),
					)
					.await;

				let StatusUpdated = Handle
					.UpdateRunStatus(
						&RunIdentifier,

						TestRunStatus::TestProviderTestRunStatusEnumType::Running,
					)
					.await;

				(
					StatusUpdated,
					Handle
						.StoreTestResults(
							&RunIdentifier,
							vec![ResultRecord(
								&format!("test{Index}"),

								TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
							)],
						)
						.await,
				)
			}));
		}

		for Task in Tasks {
			let (StatusUpdated, ResultsStored) =
				Task.await.expect("writer task");

			assert!(StatusUpdated, "status update must find its run");

			assert!(ResultsStored, "result store must find its run");
		}

		assert_eq!(
			Handle.Controllers().len(),
			32,
			"every concurrent controller must survive"
		);

		assert_eq!(
			Handle.ActiveRuns().len(),
			32,
			"every concurrent run must survive"
		);

		for Index in 0..32u32 {
			let Run = Handle
				.Run(&format!("test-run-{Index}"))
				.expect("run must exist");

			assert_eq!(
				Run.Status,
				TestRunStatus::TestProviderTestRunStatusEnumType::Running
			);

			assert_eq!(Run.ControllerIdentifier, format!("ctrl{Index}"));

			assert_eq!(Run.Results.len(), 1);

			assert_eq!(
				Run.Results
					.get(&format!("test{Index}"))
					.map(|Result| Result.Status),
				Some(TestRunStatus::TestProviderTestRunStatusEnumType::Passed)
			);
		}

		// Concurrent result writes to the same run must all survive: the actor
		// serializes each read-modify-write command.
		Handle.InsertRun("shared".to_string(), Run("shared", "ctrl0")).await;

		let mut SharedTasks = Vec::new();

		for Index in 0..32u32 {
			let Handle = Handle.clone();

			SharedTasks.push(tokio::spawn(async move {
				Handle
					.StoreTestResults(
						"shared",
						vec![ResultRecord(
							&format!("shared{Index}"),

							TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
						)],
					)
					.await
			}));
		}

		for Task in SharedTasks {
			assert!(Task.await.expect("shared result task"));
		}

		let SharedRun = Handle.Run("shared").expect("shared run");

		assert_eq!(
			SharedRun.Results.len(),
			32,
			"every concurrent result must survive"
		);

		// Concurrent status updates on the same run all succeed; the final
		// status is one of the written values.
		let Statuses = [
			TestRunStatus::TestProviderTestRunStatusEnumType::Queued,
			TestRunStatus::TestProviderTestRunStatusEnumType::Running,
			TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
			TestRunStatus::TestProviderTestRunStatusEnumType::Failed,
			TestRunStatus::TestProviderTestRunStatusEnumType::Skipped,
			TestRunStatus::TestProviderTestRunStatusEnumType::Errored,
		];

		let mut StatusTasks = Vec::new();

		for Index in 0..32usize {
			let Handle = Handle.clone();

			let Status = Statuses[Index % Statuses.len()];

			StatusTasks.push(tokio::spawn(async move {
				Handle.UpdateRunStatus("shared", Status).await
			}));
		}

		for Task in StatusTasks {
			assert!(Task.await.expect("status task"));
		}

		assert!(
			Statuses
				.contains(&Handle.Run("shared").expect("shared run").Status)
		);

		assert_eq!(
			SharedRun.Status,
			TestRunStatus::TestProviderTestRunStatusEnumType::Queued
		);
	});
}

use crate::{
	ApplicationState::State::TestProviderState::{
		Reactor::TestHelpers::{Controller, ResultRecord, Run},
		StateTestProviderState as TestProviderState,
	},
	Environment::TestProvider::TestRunStatus,
};
