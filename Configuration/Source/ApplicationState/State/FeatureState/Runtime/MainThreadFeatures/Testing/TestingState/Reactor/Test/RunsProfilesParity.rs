//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Reactor::Test::RunsProfilesParity: RunsProfilesParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TestingState::default();

		// Controllers: insert, merge, update, remove.
		State
			.Controllers
			.Insert(
				"controller-1".to_string(),

				json!({ "capabilities": 0, "controllerID": "controller-1", "label": "Unit" }),
			)
			.await;

		assert!(State.Controllers.Contains("controller-1"));

		assert_eq!(
			State
				.Controllers
				.Merge("controller-1", json!({ "label": "Unit Updated" }))
				.await,

			Some(json!({
				"controllerID": "controller-1",
				"label": "Unit Updated",
				"capabilities": 0,
			}))
		);

		assert!(
			State
				.Controllers
				.UpdateEntry("controller-1", |Controller| {
					Controller.insert("refreshStatus".to_string(), json!("refreshing"));
				})
				.await
		);

		assert_eq!(
			State.Controllers.Get("controller-1").and_then(|Controller| Controller.get("refreshStatus").cloned()),

			Some(json!("refreshing"))
		);

		// Items: insert and remove.
		State
			.Items
			.Insert(
				"test-1".to_string(),

				json!({ "controllerID": "controller-1", "id": "test-1", "label": "works" }),
			)
			.await;

		assert_eq!(State.Items.Len(), 1);

		// Profiles and run configs: insert, shallow merge, remove.
		State
			.Profiles
			.Insert(
				"controller-1/default".to_string(),

				json!({ "controllerID": "controller-1", "isDefault": true, "profileId": "default" }),
			)
			.await;

		State
			.RunConfigs
			.Insert(
				"controller-1/default".to_string(),

				json!({ "controllerID": "controller-1", "profileId": "default", "runOption": 0 }),
			)
			.await;

		assert_eq!(
			State
				.Profiles
				.Merge("controller-1/default", json!({ "isDefault": false }))
				.await,

			Some(json!({
				"controllerID": "controller-1",
				"profileId": "default",
				"isDefault": false,
			}))
		);

		assert_eq!(
			State
				.RunConfigs
				.Merge("controller-1/default", json!({ "runOption": 1 }))
				.await,

			Some(json!({
				"controllerID": "controller-1",
				"profileId": "default",
				"runOption": 1,
			}))
		);

		// Runs: mint the id, insert a running record, update its results.
		let RunNumber = State.NextRunID.Next().await;

		assert_eq!(RunNumber, 1);

		assert_eq!(State.NextRunID.Peek(), 2);

		let RunID = format!("test-run-{RunNumber}");

		State
			.Runs
			.Insert(
				RunID.clone(),

				json!({
					"controllerID": "controller-1",
					"profileId": "default",
					"results": {},
					"runId": RunID,
					"status": "running",
					"tasks": {},
				}),
			)
			.await;

		assert!(
			State
				.Runs
				.UpdateEntry(&RunID, |Run| {
					let Results = Run
						.entry("results".to_string())
						.or_insert_with(|| json!({}));

					if let Some(Object) = Results.as_object_mut() {
						Object.insert(
							"test-1".to_string(),

							json!({ "state": 3, "duration": 5, "taskId": "run", "testID": "test-1" }),
						);
					}
				})
				.await
		);

		assert_eq!(
			State
				.Runs
				.Get(&RunID)
				.and_then(|Run| Run.pointer("/results/test-1/state").cloned()),

			Some(json!(3))
		);

		assert!(
			State
				.Runs
				.Update(&RunID, move |Entry| {
					if let Some(Object) = Entry.as_object_mut() {
						Object.insert("status".to_string(), json!("passed"));

						Object.insert("finishedAt".to_string(), json!(1234));
					}
				})
				.await
		);

		assert_eq!(
			State.Runs.Get(&RunID).and_then(|Run| Run.get("status").cloned()),

			Some(json!("passed"))
		);

		// Outputs, coverage, messages and diffs: append to arrays.
		State.Outputs.Append(RunID.clone(), json!({ "output": "ok", "type": "output" })).await;

		State.Outputs.Append(RunID.clone(), json!({ "output": "done", "type": "output" })).await;

		State
			.Coverage
			.Append(RunID.clone(), json!({ "coverage": { "uri": "file:///a.ts" }, "taskId": "run" }))
			.await;

		State.Messages.Append(RunID.clone(), json!({ "messages": ["hello"], "taskId": "run" })).await;

		State
			.Diffs
			.Insert("controller-1".to_string(), json!([{ "item": "test-1", "op": 0 }]))
			.await;

		State.Retired.Insert("test-1".to_string(), json!(true)).await;

		State.DiffSubscribers.Insert("active".to_string(), json!(true)).await;

		assert_eq!(
			State.Outputs.Get(&RunID).and_then(|Outputs| Outputs.as_array().map(Vec::len)),

			Some(2)
		);

		assert_eq!(State.Coverage.Len(), 1);

		assert_eq!(State.Messages.Len(), 1);

		assert_eq!(State.Diffs.Len(), 1);

		assert_eq!(State.Retired.Get("test-1"), Some(json!(true)));

		assert_eq!(State.DiffSubscribers.Get("active"), Some(json!(true)));

		// Cloned handles share the same actor and latest snapshot.
		let Runs = State.Runs.clone();

		assert!(std::sync::Arc::ptr_eq(&Runs.Snapshot(), &State.Runs.Snapshot()));

		Runs.Insert("test-run-2".to_string(), json!({ "status": "queued" })).await;

		assert_eq!(
			State.Runs.Get("test-run-2"),

			Some(json!({ "status": "queued" }))
		);

		assert_eq!(State.Runs.Len(), 2);

		// Removal returns the removed value and is reflected in reads.
		assert_eq!(
			State.Items.Remove("test-1").await,

			Some(json!({ "id": "test-1", "controllerID": "controller-1", "label": "works" }))
		);

		assert_eq!(State.Items.Remove("test-1").await, None);

		assert_eq!(State.Items.Get("test-1"), None);

		// Each registry is an independent actor.
		assert_eq!(State.Controllers.Len(), 1);

		assert_eq!(State.Profiles.Len(), 1);

		assert_eq!(State.RunConfigs.Len(), 1);

		assert_eq!(State.Outputs.Len(), 1);

		assert_eq!(State.Runs.Len(), 2);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::TestingTestingState as TestingState;

use serde_json::json;
