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
		Store::Foundation::Vocabulary::IPC::Text_File::Read::Const
		| Store::Foundation::Vocabulary::IPC::Text_File::Write::Const
		| Store::Foundation::Vocabulary::IPC::Model::Open::Const
		| Store::Foundation::Vocabulary::IPC::Model::Close::Const
		| Store::Foundation::Vocabulary::IPC::Model::Get::Const
		| Store::Foundation::Vocabulary::IPC::Model::Get_All::Const
		| Store::Foundation::Vocabulary::IPC::Model::Revert::Const
		| Store::Foundation::Vocabulary::IPC::Model::Set_Encoding::Const
		| Store::Foundation::Vocabulary::IPC::Model::Set_Readonly::Const
		| Store::Foundation::Vocabulary::IPC::Model::Update_Content::Const
		| Store::Foundation::Vocabulary::IPC::Text::Open::Const => {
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
