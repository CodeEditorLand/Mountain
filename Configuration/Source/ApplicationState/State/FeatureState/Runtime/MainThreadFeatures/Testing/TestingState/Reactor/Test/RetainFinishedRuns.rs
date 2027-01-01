//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Reactor::Test::RetainFinishedRuns: RetainFinishedRuns

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// Below the cap nothing is pruned.
		let Small = TestingState::default();

		for Index in 1..=3u64 {
			let Key = format!("test-run-{Index}");

			Small
				.Runs
				.Insert(
					Key.clone(),

					json!({ "finishedAt": Index, "status": "passed" }),
				)
				.await;

			Small.Outputs.Append(Key.clone(), json!({ "output": "x" })).await;

			Small.Coverage.Append(Key.clone(), json!({ "coverage": {} })).await;

			Small.Messages.Append(Key.clone(), json!({ "messages": [] })).await;
		}

		Small.RetainFinishedRuns().await;

		assert_eq!(Small.Runs.Len(), 3);

		assert_eq!(Small.Outputs.Len(), 3);

		assert_eq!(Small.Coverage.Len(), 3);

		assert_eq!(Small.Messages.Len(), 3);

		// Above the cap the oldest finished runs are pruned together with
		// their outputs, coverage and messages; active runs are never touched.
		let State = TestingState::default();

		for Index in 1..=66u64 {
			let Key = format!("test-run-{Index}");

			let Status = if Index % 2 == 0 { "passed" } else { "failed" };

			State
				.Runs
				.Insert(
					Key.clone(),

					json!({ "finishedAt": Index, "status": Status }),
				)
				.await;

			State.Outputs.Append(Key.clone(), json!({ "output": Index })).await;

			State
				.Coverage
				.Append(Key.clone(), json!({ "coverage": Index }))
				.await;

			State
				.Messages
				.Append(Key.clone(), json!({ "messages": [Index] }))
				.await;
		}

		// Active run with a larger order number: never counted or pruned.
		State
			.Runs
			.Insert("test-run-999".to_string(), json!({ "status": "running" }))
			.await;

		State
			.Outputs
			.Append("test-run-999".to_string(), json!({ "output": 999 }))
			.await;

		State
			.Coverage
			.Append("test-run-999".to_string(), json!({ "coverage": 999 }))
			.await;

		State
			.Messages
			.Append("test-run-999".to_string(), json!({ "messages": [999] }))
			.await;

		assert_eq!(State.Runs.Len(), 67);

		State.RetainFinishedRuns().await;

		// 64 newest finished (3..=66) plus the active run.
		assert_eq!(State.Runs.Len(), 65);

		assert_eq!(State.Outputs.Len(), 65);

		assert_eq!(State.Coverage.Len(), 65);

		assert_eq!(State.Messages.Len(), 65);

		for Pruned in ["test-run-1", "test-run-2"] {
			assert_eq!(State.Runs.Get(Pruned), None);

			assert_eq!(State.Outputs.Get(Pruned), None);

			assert_eq!(State.Coverage.Get(Pruned), None);

			assert_eq!(State.Messages.Get(Pruned), None);
		}

		for Kept in ["test-run-3", "test-run-66", "test-run-999"] {
			assert!(State.Runs.Get(Kept).is_some(), "{Kept} run must remain");

			assert!(
				State.Outputs.Get(Kept).is_some(),

				"{Kept} outputs must remain"
			);

			assert!(
				State.Coverage.Get(Kept).is_some(),

				"{Kept} coverage must remain"
			);

			assert!(
				State.Messages.Get(Kept).is_some(),

				"{Kept} messages must remain"
			);
		}

		assert_eq!(
			State
				.Runs
				.Get("test-run-999")
				.and_then(|Run| Run.get("status").cloned()),

			Some(json!("running"))
		);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::TestingTestingState as TestingState;

use serde_json::json;
