//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::Test::SetValueRejectsEmptyPath: Set_Value_Rejects_Empty_Path

#[test]
fn Set_Value_Rejects_Empty_Path() {
	let mut Dto = MergedConfigurationStateDTO::Create(json!({}));

	assert!(Dto.SetValue("", json!(1)).is_err());

	assert_eq!(Dto.GetValue(None), json!({}));
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use serde_json::json;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO;
