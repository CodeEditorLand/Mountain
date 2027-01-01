//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty-object snapshot and spawns nothing.
	let State = ConfigurationState::default();

	assert_eq!(State.GetGlobalConfiguration(), json!({}));

	assert_eq!(State.GetWorkSpaceConfiguration(), json!({}));

	assert_eq!(State.GetMemoryConfiguration(), json!({}));

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// First async write lazily starts the global actor; the snapshot
		// reads below observe the published replacement.
		State.SetGlobalValue("editor.fontSize", json!(16)).await;

		assert_eq!(
			State.GetGlobalConfiguration(),

			json!({ "editor": { "fontSize": 16 } })
		);

		assert_eq!(
			State.with_global(|Config| Config["editor"]["fontSize"].clone()),

			json!(16)
		);

		assert_eq!(
			State.GetGlobalValue("editor"),

			Some(json!({ "fontSize": 16 }))
		);

		State
			.SetGlobalConfiguration(
				json!({ "files.autoSave": "onFocusChange" }),
			)
			.await;

		assert_eq!(
			State.GetGlobalConfiguration(),

			json!({ "files.autoSave": "onFocusChange" })
		);

		State.SetMemoryConfiguration(json!({ "editor.fontSize": 20 })).await;

		assert_eq!(
			State.GetMemoryConfiguration(),

			json!({ "editor.fontSize": 20 })
		);

		assert_eq!(
			State.with_memory(|Config| Config["editor.fontSize"].clone()),

			json!(20)
		);

		State
			.SetWorkSpaceConfiguration(
				json!({ "workbench.colorTheme": "Default Dark+" }),
			)
			.await;

		assert_eq!(
			State.GetWorkSpaceConfiguration(),

			json!({ "workbench.colorTheme": "Default Dark+" })
		);

		assert_eq!(
			State.with_workspace(|Config| {
				Config["workbench.colorTheme"].clone()
			}),

			json!("Default Dark+")
		);
	});
}

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState;
