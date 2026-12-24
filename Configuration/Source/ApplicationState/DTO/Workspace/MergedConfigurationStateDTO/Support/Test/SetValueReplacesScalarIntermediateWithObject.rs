//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::Test::SetValueReplacesScalarIntermediateWithObject: Set_Value_Replaces_Scalar_Intermediate_With_Object

#[test]
fn Set_Value_Replaces_Scalar_Intermediate_With_Object() {
	let mut Dto =
		MergedConfigurationStateDTO::Create(json!({ "editor": "on" }));

	Dto.SetValue("editor.fontSize", json!(14)).expect("set leaf");

	assert_eq!(Dto.GetValue(Some("editor.fontSize")), json!(14));

	assert_eq!(Dto.GetValue(Some("editor")), json!({ "fontSize": 14 }));
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use serde_json::json;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
