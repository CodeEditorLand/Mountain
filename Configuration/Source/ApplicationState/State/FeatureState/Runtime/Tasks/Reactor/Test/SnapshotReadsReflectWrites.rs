//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Tasks::default();

		assert_eq!(State.Get(7), None);

		assert_eq!(State.GetTask(7), None);

		assert!(State.Providers().is_empty());

		assert!(!State.HasProviders());

		assert_eq!(State.ProviderHandleForType("shell"), None);

		assert_eq!(State.TaskIDForSignature("missing"), None);

		// The run-ID counter starts at 1 and increments monotonically.
		assert_eq!(State.NextID().await, 1);

		assert_eq!(State.NextID().await, 2);

		State
			.Insert(
				7,

				json!({
					"name": "build",
					"pid": 123,
					"state": "running",
					"taskId": "task-7",
				}),
			)
			.await;

		assert_eq!(
			State.Get(7),

			Some(json!({
				"state": "running",
				"pid": 123,
				"name": "build",
				"taskId": "task-7",
			}))
		);

		assert_eq!(State.Get(8), None);

		State.SetState(7, "preparing").await;

		let Entry = State.Get(7).expect("execution");

		assert_eq!(Entry["state"], json!("preparing"));

		assert_eq!(Entry["pid"], json!(123));

		assert_eq!(Entry["name"], json!("build"));

		// Updating an absent execution is a no-op.
		State.SetState(999, "running").await;

		assert_eq!(State.Get(999), None);

		State.StoreTask(7, json!({ "name": "build", "type": "shell" })).await;

		assert_eq!(
			State.GetTask(7),

			Some(json!({ "name": "build", "type": "shell" }))
		);

		assert_eq!(State.GetTask(8), None);

		State.Finish(7, Some(5)).await;

		let Ended = State.Get(7).expect("ended execution");

		assert_eq!(Ended["state"], json!("ended"));

		assert_eq!(Ended["exitCode"], json!(5));

		assert!(Ended["endedAt"].as_u64().is_some());

		assert_eq!(Ended["pid"], json!(123));

		assert_eq!(Ended["name"], json!("build"));

		// Finishing an existing entry with no exit code keeps its old code.
		State.Insert(9, json!({ "exitCode": 7, "state": "running" })).await;

		State.Finish(9, None).await;

		let Ended = State.Get(9).expect("ended execution");

		assert_eq!(Ended["state"], json!("ended"));

		assert_eq!(Ended["exitCode"], json!(7));

		// Finishing an absent ID inserts an ended record.
		State.Finish(42, None).await;

		let Created = State.Get(42).expect("created ended execution");

		assert_eq!(Created["state"], json!("ended"));

		assert_eq!(Created["id"], json!(42));

		assert_eq!(Created["exitCode"], Value::Null);

		assert!(Created["endedAt"].as_u64().is_some());

		// Finishing a non-object entry replaces it with an ended object.
		State.Insert(43, json!("not-an-object")).await;

		State.Finish(43, Some(1)).await;

		let Replaced = State.Get(43).expect("replaced execution");

		assert_eq!(Replaced["state"], json!("ended"));

		assert_eq!(Replaced["exitCode"], json!(1));

		// Removing drops only the execution; stored task definitions remain.
		State.Remove(7).await;

		assert_eq!(State.Get(7), None);

		assert_eq!(
			State.GetTask(7),

			Some(json!({ "name": "build", "type": "shell" }))
		);

		// Removing an absent execution is a no-op.
		State.Remove(7).await;

		assert_eq!(State.Get(7), None);
	});
}

use serde_json::{Value, json};

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::RuntimeTasksRow as Tasks;
