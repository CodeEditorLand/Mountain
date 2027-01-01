//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::ScopesAreIndependent: ScopesAreIndependent

#[test]
fn Fn() {

	let State = ConfigurationState::default();

	assert!(State.GetGlobalMemento().is_empty());

	assert!(State.GetWorkSpaceMemento().is_empty());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The same key in both scopes holds independent values.
		State
			.SetGlobalMementoValue("shared".to_string(), json!("global"))
			.await;

		State
			.SetWorkSpaceMementoValue("shared".to_string(), json!("workspace"))
			.await;

		State.SetGlobalMementoValue("global-only".to_string(), json!(1)).await;

		State
			.SetWorkSpaceMementoValue("workspace-only".to_string(), json!(2))
			.await;

		assert_eq!(
			State.GetGlobalMementoValue("shared"),

			Some(json!("global"))
		);

		assert_eq!(
			State.GetWorkSpaceMementoValue("shared"),

			Some(json!("workspace"))
		);

		assert_eq!(State.GetGlobalMemento().len(), 2);

		assert_eq!(State.GetWorkSpaceMemento().len(), 2);

		assert_eq!(State.GetGlobalMementoValue("workspace-only"), None);

		assert_eq!(State.GetWorkSpaceMementoValue("global-only"), None);

		// Clearing the global scope leaves the workspace scope untouched.
		State.ClearGlobalMemento().await;

		assert!(State.GetGlobalMemento().is_empty());

		assert_eq!(State.GetGlobalMementoValue("shared"), None);

		assert_eq!(
			State.GetWorkSpaceMementoValue("shared"),

			Some(json!("workspace"))
		);

		assert_eq!(State.GetWorkSpaceMemento().len(), 2);

		// Replacing the workspace map whole leaves the global scope untouched.
		State
			.SetGlobalMementoValue("global-again".to_string(), json!("kept"))
			.await;

		State
			.SetWorkSpaceMemento(BBTreeMap::from([
				("k".to_string(), json!(1)),

				("other".to_string(), json!(2)),
			]))
			.await;

		assert_eq!(State.GetWorkSpaceMemento().len(), 2);

		assert_eq!(State.GetGlobalMemento().len(), 1);

		assert_eq!(
			State.GetGlobalMementoValue("global-again"),

			Some(json!("kept"))
		);

		// Clearing one workspace value leaves its siblings and global intact.
		State.ClearWorkSpaceMementoValue("k").await;

		assert_eq!(State.GetWorkSpaceMementoValue("k"), None);

		assert_eq!(State.GetWorkSpaceMementoValue("other"), Some(json!(2)));

		assert_eq!(
			State.GetGlobalMementoValue("global-again"),

			Some(json!("kept"))
		);

		// Replacing the global map whole leaves the workspace scope untouched.
		State
			.SetGlobalMemento(BBTreeMap::from([("g".to_string(), json!(true))]))
			.await;

		assert_eq!(State.GetGlobalMemento().len(), 1);

		assert_eq!(State.GetGlobalMementoValue("g"), Some(json!(true)));

		assert_eq!(State.GetGlobalMementoValue("global-again"), None);

		assert_eq!(State.GetWorkSpaceMementoValue("other"), Some(json!(2)));

		// Clearing the workspace scope leaves the global scope untouched.
		State.ClearWorkSpaceMemento().await;

		assert!(State.GetWorkSpaceMemento().is_empty());

		assert_eq!(State.GetWorkSpaceMementoValue("other"), None);

		assert_eq!(State.GetGlobalMementoValue("g"), Some(json!(true)));
	});
}


use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState;

use bbtree::unsync::BBTreeMap;
