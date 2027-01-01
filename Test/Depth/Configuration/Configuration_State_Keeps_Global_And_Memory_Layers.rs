//! # LibraryMountain::Test::Depth::Configuration::Configuration_State_Keeps_Global_And_Memory_Layers: Configuration_State_Keeps_Global_And_Memory_Layers

#[cfg(not(feature = "ReactorConfiguration"))]
#[test]
fn Fn() {

	let State = ConfigurationState::default();

	State.SetGlobalValue("editor.fontSize", json!(16));

	assert_eq!(
		State.GetGlobalConfiguration(),

		json!({ "editor": { "fontSize": 16 } })
	);

	State.SetMemoryConfiguration(json!({ "editor.fontSize": 20 }));

	assert_eq!(
		State.GetMemoryConfiguration(),

		json!({ "editor.fontSize": 20 })
	);

	State.SetGlobalValue(
		&(0..52).map(|Index| format!("k{Index}")).collect::<Vec<_>>().join("."),

		json!(1),
	);

	assert_eq!(
		State.GetGlobalConfiguration(),

		json!({ "editor": { "fontSize": 16 } }),

		"a refused path must leave the global tree unchanged"
	);
}

#[cfg(feature = "ReactorConfiguration")]
#[tokio::test]
async fn Fn() {

	let State = ConfigurationState::default();

	State.SetGlobalValue("editor.fontSize", json!(16)).await;

	assert_eq!(
		State.GetGlobalConfiguration(),

		json!({ "editor": { "fontSize": 16 } })
	);

	State.SetMemoryConfiguration(json!({ "editor.fontSize": 20 })).await;

	assert_eq!(
		State.GetMemoryConfiguration(),

		json!({ "editor.fontSize": 20 })
	);

	State
		.SetGlobalValue(
			&(0..52)
				.map(|Index| format!("k{Index}"))
				.collect::<Vec<_>>()
				.join("."),

			json!(1),
		)
		.await;

	assert_eq!(
		State.GetGlobalConfiguration(),

		json!({ "editor": { "fontSize": 16 } }),

		"a refused path must leave the global tree unchanged"
	);
}

use std::path::PathBuf;

use serde_json::json;

use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	State::ConfigurationState::StateConfigurationState as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
