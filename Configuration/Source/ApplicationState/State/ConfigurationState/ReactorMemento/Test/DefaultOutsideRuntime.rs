//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// A local handle can be built and read outside any Tokio runtime: no task
	// is spawned until the first async write.
	let Handle = Handle::new();

	assert!(Handle.IsEmpty());

	assert_eq!(Handle.Len(), 0);

	assert_eq!(Handle.GetValue("missing"), None);

	assert!(Handle.GetAll().is_empty());

	assert!(Handle.Snapshot().is_empty());

	// `ConfigurationState::default()` is also valid outside a runtime: both
	// memento scopes start empty and no actor is spawned.
	let State = ConfigurationState::default();

	assert!(State.GetGlobalMemento().is_empty());

	assert!(State.GetWorkSpaceMemento().is_empty());

	assert_eq!(State.GetGlobalMementoValue("missing"), None);

	assert_eq!(State.GetWorkSpaceMementoValue("missing"), None);

	// `SeedInitial` publishes the persisted map before the actor starts;
	// synchronous snapshot reads observe it immediately.
	let Seeded = Handle::new();

	assert!(Seeded.SeedInitial(BBTreeMap::from([(
		"seeded".to_string(),

		json!({"value": 1}),
	)])));

	assert_eq!(Seeded.GetValue("seeded"), Some(json!({"value": 1})));

	assert_eq!(Seeded.GetAll().len(), 1);

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The first async write lazily starts the actor whose initial state is
		// the seeded snapshot, so the seeded key survives.
		Seeded.SetValue("later".to_string(), json!(2)).await;

		assert_eq!(Seeded.GetValue("seeded"), Some(json!({"value": 1})));

		assert_eq!(Seeded.GetValue("later"), Some(json!(2)));

		assert_eq!(Seeded.Len(), 2);

		// Once the actor has started, seeding is refused and leaves the state
		// unchanged; callers must use `ReplaceAll`.
		assert!(!Seeded.SeedInitial(BBTreeMap::new()));

		assert_eq!(Seeded.GetValue("later"), Some(json!(2)));

		assert_eq!(Seeded.GetValue("seeded"), Some(json!({"value": 1})));

		// ConfigurationState writers lazily start their scope actors too.
		State
			.SetGlobalMementoValue("outside".to_string(), json!("global"))
			.await;

		State
			.SetWorkSpaceMementoValue("outside".to_string(), json!("workspace"))
			.await;

		assert_eq!(
			State.GetGlobalMementoValue("outside"),

			Some(json!("global"))
		);

		assert_eq!(
			State.GetWorkSpaceMementoValue("outside"),

			Some(json!("workspace"))
		);
	});
}


use serde_json::json;

use super::super::Handle::Handle;

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState;

use bbtree::unsync::BBTreeMap;
