//! # LibraryMountain::IPC::WindServiceHandlers::Model::ModelRouterOff: refuse document commands without the capability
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

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Routes model and textFile commands to a refusal when the capability is
/// not compiled in.
pub(crate) async fn route(
	_ApplicationHandle:tauri::AppHandle,

	_RunTime:Arc<ApplicationRunTime>,

	command:&str,

	_Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		Store::Vocabulary::IPC::Text_File_Read
		| Store::Vocabulary::IPC::Text_File_Write
		| Store::Vocabulary::IPC::Model_Open
		| Store::Vocabulary::IPC::Model_Close
		| Store::Vocabulary::IPC::Model_Get
		| Store::Vocabulary::IPC::Model_Get_All
		| Store::Vocabulary::IPC::Model_Revert
		| Store::Vocabulary::IPC::Model_Set_Encoding
		| Store::Vocabulary::IPC::Model_Set_Readonly
		| Store::Vocabulary::IPC::Model_Update_Content
		| Store::Vocabulary::IPC::Text_Open => {
			Some(Err(String::from(
				"capability `DocumentService` is not compiled in this build",
			)))
		},

		_ => None,
	}
}
