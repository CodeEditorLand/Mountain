//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::Test::SetValueWritesNestedLeafAndKeepsParent: Set_Value_Writes_Nested_Leaf_And_Keeps_Parent

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use serde_json::json;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;

#[test]
fn Set_Value_Writes_Nested_Leaf_And_Keeps_Parent() {
	let mut Dto = MergedConfigurationStateDTO::Create(json!({}));

	Dto.SetValue("editor.fontSize", json!(16)).expect("set leaf");

	assert_eq!(Dto.GetValue(Some("editor.fontSize")), json!(16));

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16 }),
		"the parent object must keep the leaf key"
	);

	Dto.SetValue("editor.tabSize", json!(4)).expect("set sibling");

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16, "tabSize": 4 })
	);
}
