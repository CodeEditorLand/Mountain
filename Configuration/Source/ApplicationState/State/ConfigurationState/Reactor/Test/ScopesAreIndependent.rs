//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor::Test::ScopesAreIndependent: ScopesAreIndependent

#[test]
fn Fn() {

	let State = ConfigurationState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The same key written to each scope stays in that scope's own tree.
		State.SetGlobalValue("editor.fontSize", json!(14)).await;

		State.SetWorkSpaceConfiguration(json!({ "editor.fontSize": 18 })).await;

		State.SetMemoryConfiguration(json!({ "editor.fontSize": 22 })).await;

		assert_eq!(
			State.GetGlobalConfiguration(),

			json!({ "editor": { "fontSize": 14 } })
		);

		assert_eq!(
			State.GetWorkSpaceConfiguration(),

			json!({ "editor.fontSize": 18 })
		);

		assert_eq!(
			State.GetMemoryConfiguration(),

			json!({ "editor.fontSize": 22 })
		);

		// Replacing the workspace tree must not touch global or memory.
		State
			.SetWorkSpaceConfiguration(
				json!({ "terminal.integrated.fontSize": 11 }),
			)
			.await;

		assert_eq!(
			State.GetGlobalConfiguration(),

			json!({ "editor": { "fontSize": 14 } })
		);

		assert_eq!(
			State.GetMemoryConfiguration(),

			json!({ "editor.fontSize": 22 })
		);

		assert_eq!(
			State.with_workspace(|Config| Config.clone()),

			json!({ "terminal.integrated.fontSize": 11 })
		);

		// A cloned state shares the same per-scope handles (snapshot and
		// actor), so writes through the clone are visible through the
		// original.
		let Clone = State.clone();

		Clone.SetMemoryConfiguration(json!({ "editor.tabSize": 2 })).await;

		assert_eq!(
			State.GetMemoryConfiguration(),

			json!({ "editor.tabSize": 2 })
		);

		assert_eq!(
			State.GetGlobalConfiguration(),

			json!({ "editor": { "fontSize": 14 } })
		);
	});
}

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState;
