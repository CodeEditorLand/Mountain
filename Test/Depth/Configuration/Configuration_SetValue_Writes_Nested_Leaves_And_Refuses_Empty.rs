//! # LibraryMountain::Test::Depth::Configuration::Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty: Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty

#[test]
fn Fn() {

	let mut DTO = MergedConfigurationStateDTO::Create(json!({}));

	DTO.SetValue("editor.fontSize", json!(16)).expect("set leaf");

	assert_eq!(DTO.GetValue(Some("editor.fontSize")), json!(16));

	assert_eq!(
		DTO.GetValue(Some("editor")),

		json!({ "fontSize": 16 }),

		"a.b must store b under a, never replace a"
	);

	DTO.SetValue("editor.tabSize", json!(4)).expect("set sibling");

	assert_eq!(
		DTO.GetValue(Some("editor")),

		json!({ "fontSize": 16, "tabSize": 4 })
	);

	assert!(DTO.SetValue("", json!(1)).is_err(), "empty path must be refused");

	let mut Scalar =
		MergedConfigurationStateDTO::Create(json!({ "editor": "on" }));

	Scalar
		.SetValue("editor.fontSize", json!(14))
		.expect("replace scalar intermediate");

	assert_eq!(Scalar.GetValue(Some("editor")), json!({ "fontSize": 14 }));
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
