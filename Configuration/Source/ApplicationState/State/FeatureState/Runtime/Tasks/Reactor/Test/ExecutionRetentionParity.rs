//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Test::ExecutionRetentionParity: ExecutionRetentionParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Tasks::default();

		// ID 1 stays active throughout; IDs 2..=258 are finished below.
		State.Insert(1, json!({ "state": "running" })).await;

		State.StoreTask(1, json!({ "name": "active" })).await;

		let Last = MaxRetainedExecutions as u64 + 2;

		for ID in 2..=Last {
			State.Insert(ID, json!({ "state": "running" })).await;

			State.StoreTask(ID, json!({ "name": format!("task-{ID}") })).await;
		}

		for ID in 2..=Last {
			State.Finish(ID, Some(ID as i64)).await;
		}

		// Finishing ID 258 raised the ended count to 257, so the oldest ended
		// execution (ID 2) and its definition were evicted.
		assert_eq!(State.Get(2), None);

		assert_eq!(State.GetTask(2), None);

		assert!(State.Get(3).is_some());

		assert!(State.GetTask(3).is_some());

		let Ended = State.Get(Last).expect("newest ended execution retained");

		assert_eq!(Ended["state"], json!("ended"));

		assert_eq!(Ended["exitCode"], json!(Last as i64));

		assert!(State.GetTask(Last).is_some());

		assert_eq!(
			State.Reactor.Read(|Snapshot| {
				Snapshot
					.ActiveExecutions
					.range_cloned::<u64, _>(..)
					.filter(|(_, Entry)| {
						Entry.get("state").and_then(Value::as_str)

							== Some("ended")
					})
					.count()
			}),

			MaxRetainedExecutions
		);

		// The active execution is never evicted even though its ID is the
		// smallest in the map.
		assert_eq!(State.Get(1), Some(json!({ "state": "running" })));

		assert_eq!(State.GetTask(1), Some(json!({ "name": "active" })));

		// One more finished execution evicts the next oldest ended one (ID 3)
		// and its definition, leaving the active entry untouched.
		State.Finish(Last + 1, None).await;

		assert_eq!(State.Get(3), None);

		assert_eq!(State.GetTask(3), None);

		assert!(State.Get(Last + 1).is_some());

		assert_eq!(State.Get(1), Some(json!({ "state": "running" })));

		assert_eq!(State.GetTask(1), Some(json!({ "name": "active" })));
	});
}

use serde_json::{Value, json};

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::{
	MaxRetainedExecutions::Const as MaxRetainedExecutions,
	RuntimeTasksRow as Tasks,
};
