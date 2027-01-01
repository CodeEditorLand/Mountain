//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor::Test::RefusedPathLeavesTreeUnchanged: RefusedPathLeavesTreeUnchanged

#[test]
fn Fn() {

	let State = ConfigurationState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		State.SetGlobalValue("editor.fontSize", json!(16)).await;

		let TooDeep = (0..52)
			.map(|Index| format!("k{Index}"))
			.collect::<Vec<_>>()
			.join(".");

		State.SetGlobalValue(&TooDeep, json!(1)).await;

		assert_eq!(
			State.GetGlobalConfiguration(),

			json!({ "editor": { "fontSize": 16 } }),

			"a refused path must leave the global tree unchanged"
		);

		State.SetGlobalValue("", json!(1)).await;

		assert_eq!(
			State.GetGlobalConfiguration(),

			json!({ "editor": { "fontSize": 16 } }),

			"an empty path must leave the global tree unchanged"
		);
	});
}

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState;
