//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::ModelRouterOff: refuse document commands without the capability
//!
//! ## Contract
//!
//! - `route(<ApplicationHandle>, <RunTime>, <Command>, <Arguments>) ->
//!   Option<Result<Value, String>>`: refuses `textFile:read`, `textFile:write`,
//!   `model:open`, `model:close`, `model:get`, `model:getAll`, `model:revert`,
//!   `model:setEncoding`, `model:setReadonly`, `model:updateContent` and
//!   `text:open` with `"capability `DocumentService` is not compiled in this
//!   build"`.
//! - Refuses those commands with an `Err` instead of returning `Ok(null)`
//!   (mechanism: `match` returning `Some(Err(...))`).
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `textFile:save` and `workspace:openTextDocument` are not refused here and
//!   fall through to `None`.
//!
//! Because: failing loudly keeps a missing capability visible instead of
//! letting the command disappear into a silent `Ok(Value::Null)`.

/// Routes model and textFile commands to a refusal when the capability is
/// not compiled in.
pub(crate) async fn route(
	_ApplicationHandle: tauri::AppHandle,

	_RunTime: Arc<ApplicationRunTime>,

	command: &str,

	_Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		Store::Foundation::Vocabulary::IPC::Text_File_Read
		| Store::Foundation::Vocabulary::IPC::Text_File_Write
		| Store::Foundation::Vocabulary::IPC::Model_Open
		| Store::Foundation::Vocabulary::IPC::Model_Close
		| Store::Foundation::Vocabulary::IPC::Model_Get
		| Store::Foundation::Vocabulary::IPC::Model_Get_All
		| Store::Foundation::Vocabulary::IPC::Model_Revert
		| Store::Foundation::Vocabulary::IPC::Model_Set_Encoding
		| Store::Foundation::Vocabulary::IPC::Model_Set_Readonly
		| Store::Foundation::Vocabulary::IPC::Model_Update_Content
		| Store::Foundation::Vocabulary::IPC::Text_Open => {
			Some(Err(String::from(
				"capability `DocumentService` is not compiled in this build",
			)))
		},

		_ => None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
