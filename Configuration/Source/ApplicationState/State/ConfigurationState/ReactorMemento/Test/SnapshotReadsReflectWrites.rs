//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Handle = Handle::new();

	// Hold a published snapshot across later writes: it must stay immutable.
	let Before = Handle.Snapshot();

	assert!(Before.is_empty());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		Handle.SetValue("alpha".to_string(), json!({"n": 1})).await;

		assert_eq!(Handle.GetValue("alpha"), Some(json!({"n": 1})));

		assert_eq!(Handle.GetAll().len(), 1);

		assert_eq!(Handle.Len(), 1);

		assert!(!Handle.IsEmpty());

		// The previous snapshot is untouched; a fresh snapshot carries the
		// write.
		assert!(Before.is_empty(), "published snapshot must stay immutable");

		let After = Handle.Snapshot();

		assert_eq!(
			After.read("alpha", |_, Value| Value.clone()),

			Some(json!({"n": 1}))
		);

		// Overwriting publishes a new snapshot and leaves the old one intact.
		Handle.SetValue("alpha".to_string(), json!({"n": 2})).await;

		assert_eq!(Handle.GetValue("alpha"), Some(json!({"n": 2})));

		assert_eq!(
			After.read("alpha", |_, Value| Value.clone()),

			Some(json!({"n": 1}))
		);

		// Typed read commands are linearized with writes.
		assert_eq!(Handle.GetValueAsync("alpha").await, Some(json!({"n": 2})));

		assert_eq!(Handle.GetAllAsync().await.map(|All| All.len()), Some(1));

		Handle.ClearValue("alpha").await;

		assert_eq!(Handle.GetValue("alpha"), None);

		assert!(Handle.IsEmpty());

		assert_eq!(Handle.Len(), 0);

		// ConfigurationState getters read the latest snapshots synchronously.
		let State = ConfigurationState::default();

		State
			.SetGlobalMementoValue("global.key".to_string(), json!("global"))
			.await;

		State
			.SetWorkSpaceMementoValue(
				"workspace.key".to_string(),

				json!("workspace"),
			)
			.await;

		assert_eq!(
			State.GetGlobalMementoValue("global.key"),

			Some(json!("global"))
		);

		assert_eq!(
			State.GetWorkSpaceMementoValue("workspace.key"),

			Some(json!("workspace"))
		);

		assert_eq!(State.GetGlobalMemento().len(), 1);

		assert_eq!(State.GetWorkSpaceMemento().len(), 1);
	});
}

use serde_json::json;

use super::super::Handle::Handle;

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState;
