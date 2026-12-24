//! # LibraryMountain::Test::Depth::Configuration::Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty: Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty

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

#[test]
fn Fn() {
	let mut Dto = MergedConfigurationStateDTO::Create(json!({}));

	Dto.SetValue("editor.fontSize", json!(16)).expect("set leaf");

	assert_eq!(Dto.GetValue(Some("editor.fontSize")), json!(16));

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16 }),
		"a.b must store b under a, never replace a"
	);

	Dto.SetValue("editor.tabSize", json!(4)).expect("set sibling");

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16, "tabSize": 4 })
	);

	assert!(Dto.SetValue("", json!(1)).is_err(), "empty path must be refused");

	let mut Scalar =
		MergedConfigurationStateDTO::Create(json!({ "editor": "on" }));

	Scalar
		.SetValue("editor.fontSize", json!(14))
		.expect("replace scalar intermediate");

	assert_eq!(Scalar.GetValue(Some("editor")), json!({ "fontSize": 14 }));
}
