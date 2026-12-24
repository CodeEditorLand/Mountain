//! # LibraryMountain::Test::Depth::Configuration::Configuration_State_Keeps_Global_And_Memory_Layers: Configuration_State_Keeps_Global_And_Memory_Layers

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

	let Deep =
		(0..52).map(|Index| format!("k{Index}")).collect::<Vec<_>>().join(".");

	State.SetGlobalValue(&Deep, json!(1));

	assert_eq!(
		State.GetGlobalConfiguration(),
		json!({ "editor": { "fontSize": 16 } }),
		"a refused path must leave the global tree unchanged"
	);
}

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Contains_All::Fn as Contains_All;
use crate::Support::Read::Fn as Read;
use crate::Support::Root::Fn as Root;
