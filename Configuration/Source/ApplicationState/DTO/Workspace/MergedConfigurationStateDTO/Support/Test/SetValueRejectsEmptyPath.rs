//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::Test::SetValueRejectsEmptyPath: Set_Value_Rejects_Empty_Path

#[test]
fn Set_Value_Rejects_Empty_Path() {

	let mut DTO = MergedConfigurationStateDTO::Create(json!({}));

	assert!(DTO.SetValue("", json!(1)).is_err());

	assert_eq!(DTO.GetValue(None), json!({}));
}

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	dev_log,
};
