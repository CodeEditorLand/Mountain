//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Test::DefinitionRetentionParity: DefinitionRetentionParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// Without active executions every definition is evictable, so storing
		// 257 definitions evicts the smallest ID (1).
		let State = Tasks::default();

		let Last = MaxRetainedDefinitions as u64 + 1;

		for ID in 1..=Last {
			State.StoreTask(ID, json!({ "name": format!("task-{ID}") })).await;
		}

		assert_eq!(State.GetTask(1), None);

		assert_eq!(State.GetTask(2), Some(json!({ "name": "task-2" })));

		assert_eq!(
			State.GetTask(Last),

			Some(json!({ "name": format!("task-{Last}") }))
		);

		let Count = State.Reactor.Read(|Snapshot| {
			Snapshot.TaskDefinitions.range_cloned::<u64, _>(..).count()
		});

		assert_eq!(Count, MaxRetainedDefinitions);

		// An active (running) execution protects its definition from eviction;
		// an ended execution's definition is evictable.
		let State = Tasks::default();

		State.Insert(1, json!({ "state": "running" })).await;

		State.Insert(2, json!({ "state": "ended" })).await;

		let Last = MaxRetainedDefinitions as u64 + 2;

		for ID in 1..=Last {
			State.StoreTask(ID, json!({ "name": format!("task-{ID}") })).await;
		}

		assert_eq!(State.GetTask(1), Some(json!({ "name": "task-1" })));

		assert_eq!(State.GetTask(2), None);

		assert_eq!(State.GetTask(3), None);

		assert_eq!(State.GetTask(4), Some(json!({ "name": "task-4" })));

		assert_eq!(
			State.GetTask(Last),

			Some(json!({ "name": format!("task-{Last}") }))
		);

		let Count = State.Reactor.Read(|Snapshot| {
			Snapshot.TaskDefinitions.range_cloned::<u64, _>(..).count()
		});

		assert_eq!(Count, MaxRetainedDefinitions);
	});
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::{
	MaxRetainedDefinitions::Const as MaxRetainedDefinitions,
	Struct as Tasks,
};
