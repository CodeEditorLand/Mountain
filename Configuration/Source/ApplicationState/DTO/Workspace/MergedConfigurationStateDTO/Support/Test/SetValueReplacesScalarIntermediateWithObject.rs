//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::Test::SetValueReplacesScalarIntermediateWithObject: Set_Value_Replaces_Scalar_Intermediate_With_Object

#[test]
fn Set_Value_Replaces_Scalar_Intermediate_With_Object() {

	let mut DTO =
		MergedConfigurationStateDTO::Create(json!({ "editor": "on" }));

	DTO.SetValue("editor.fontSize", json!(14)).expect("set leaf");

	assert_eq!(DTO.GetValue(Some("editor.fontSize")), json!(14));

	assert_eq!(DTO.GetValue(Some("editor")), json!({ "fontSize": 14 }));
}

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	dev_log,
};
