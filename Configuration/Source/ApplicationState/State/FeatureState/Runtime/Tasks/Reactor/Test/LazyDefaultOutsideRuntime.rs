//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Test::LazyDefaultOutsideRuntime: LazyDefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with empty snapshots and spawns nothing.
	let State = Tasks::default();

	assert_eq!(State.Get(1), None);

	assert_eq!(State.GetTask(1), None);

	assert!(State.Providers().is_empty());

	assert!(!State.HasProviders());

	assert_eq!(State.ProviderHandleForType("shell"), None);

	assert_eq!(State.TaskIDForSignature("sig"), None);

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The first async write lazily starts the actor; snapshot reads below
		// observe the published writes.
		assert_eq!(State.NextID().await, 1);

		State.Insert(1, json!({ "state": "running" })).await;

		assert_eq!(State.Get(1), Some(json!({ "state": "running" })));

		State.StoreTask(1, json!({ "name": "build" })).await;

		assert_eq!(State.GetTask(1), Some(json!({ "name": "build" })));
	});
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::RuntimeTasksRow as Tasks;
