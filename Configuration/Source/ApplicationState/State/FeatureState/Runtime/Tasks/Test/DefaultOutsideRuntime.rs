//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// Default mode is synchronous and must work outside a Tokio runtime.
	let State = Tasks::default();

	assert_eq!(State.NextID(), 1);

	assert_eq!(State.NextID(), 2);

	State.Insert(7, json!({ "state": "running" }));

	assert_eq!(State.Get(7), Some(json!({ "state": "running" })));

	State.SetState(7, "preparing");

	assert_eq!(State.Get(7).unwrap()["state"], json!("preparing"));

	State.StoreTask(7, json!({ "name": "build" }));

	assert_eq!(State.GetTask(7), Some(json!({ "name": "build" })));

	State.Finish(7, Some(0));

	let Ended = State.Get(7).expect("ended execution");

	assert_eq!(Ended["state"], json!("ended"));

	assert_eq!(Ended["exitCode"], json!(0));

	State.Remove(7);

	assert_eq!(State.Get(7), None);

	State.RegisterProvider(2, "shell");

	assert_eq!(State.ProviderHandleForType("shell"), Some(2));

	assert!(State.HasProviders());

	State.UnregisterProvider(2);

	assert!(!State.HasProviders());

	State.RememberTaskSignature("sig".to_string(), 5);

	assert_eq!(State.TaskIDForSignature("sig"), Some(5));
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::RuntimeTasksRow as Tasks;
