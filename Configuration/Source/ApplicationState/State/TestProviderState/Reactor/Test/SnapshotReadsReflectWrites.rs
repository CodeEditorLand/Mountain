//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TestProviderState::default();

		let Handle = State.Handle.clone();

		let Before = Handle.Snapshot();

		assert!(Before.Controllers.is_empty());

		assert!(Before.ActiveRuns.is_empty());

		Handle
			.InsertController(
				"rust-analyzer".to_string(),

				Controller(
					"rust-analyzer",

					"Rust Analyzer",

					Some("cocoon-main"),
				),
			)
			.await;

		assert!(Handle.ContainsController("rust-analyzer"));

		assert_eq!(
			Handle
				.Controller("rust-analyzer")
				.map(|Controller| Controller.Label),

			Some("Rust Analyzer".to_string())
		);

		assert_eq!(Handle.Read(|Snapshot| Snapshot.Controllers.len()), 1);

		assert!(
			Before.Controllers.is_empty(),

			"a previously published snapshot must stay immutable"
		);

		let AfterController = Handle.Snapshot();

		assert!(!Arc::ptr_eq(&Before, &AfterController));

		assert_eq!(AfterController.Controllers.len(), 1);

		Handle
			.InsertRun(
				"test-run-1".to_string(),

				Run("test-run-1", "rust-analyzer"),
			)
			.await;

		assert_eq!(
			Handle.Run("test-run-1").map(|Run| Run.Status),

			Some(TestRunStatus::TestProviderTestRunStatusEnumType::Queued)
		);

		let AfterRun = Handle.Snapshot();

		assert!(!Arc::ptr_eq(&AfterController, &AfterRun));

		assert_eq!(AfterRun.ActiveRuns.len(), 1);

		assert!(AfterController.ActiveRuns.is_empty());

		assert!(
			Handle
				.UpdateRunStatus("test-run-1", TestRunStatus::TestProviderTestRunStatusEnumType::Running)
				.await
		);

		assert_eq!(
			Handle.Run("test-run-1").map(|Run| Run.Status),

			Some(TestRunStatus::TestProviderTestRunStatusEnumType::Running)
		);

		assert_eq!(
			AfterRun.ActiveRuns.get("test-run-1").map(|Run| Run.Status),

			Some(TestRunStatus::TestProviderTestRunStatusEnumType::Queued)
		);

		assert!(
			Handle
				.StoreTestResults(
					"test-run-1",

					vec![ResultRecord("test-a", TestRunStatus::TestProviderTestRunStatusEnumType::Failed)],
				)
				.await
		);

		assert_eq!(
			Handle.Run("test-run-1").map(|Run| Run.Results.len()),

			Some(1)
		);

		assert_eq!(
			Handle
				.Run("test-run-1")
				.and_then(|Run| Run.Results.get("test-a").cloned())
				.map(|Result| Result.Status),

			Some(TestRunStatus::TestProviderTestRunStatusEnumType::Failed)
		);

		assert_eq!(
			Handle.Read(|Snapshot| {
				Snapshot
					.ActiveRuns
					.get("test-run-1")
					.map(|Run| Run.Results.len())
			}),

			Some(1)
		);

		Handle.RemoveRun("test-run-1").await;

		assert!(Handle.Run("test-run-1").is_none());

		assert!(Handle.Read(|Snapshot| Snapshot.ActiveRuns.is_empty()));
	});
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::TestProviderState::{
		Reactor::TestHelpers::{Controller, ResultRecord, Run},
		StateTestProviderState as TestProviderState,
	},
	Environment::TestProvider::TestRunStatus,
};
