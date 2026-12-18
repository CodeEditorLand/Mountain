//! # Mountain::IPC::WindServiceHandlers::Model::ModelRouterOff
//!
//! ## What this is
//!
//! Model + textFile command router when `DocumentService` is compiled out: the
//! handlers live behind `#[LandRail::when("Capability/DocumentService")]`, so
//! this fallback refuses each document command by name instead of letting it
//! disappear into a silent `Ok(Value::Null)`.
//!
//! ## What it refuses
//!
//! - `textFile:read`, `textFile:write`, `model:open`, `model:close`,
//!   `model:get`, `model:getAll`, `model:updateContent` and `text:open`: error
//!   naming the missing capability.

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
		| Store::Vocabulary::IPC::Model_Update_Content
		| Store::Vocabulary::IPC::Text_Open => {
			Some(Err(String::from(
				"capability `DocumentService` is not compiled in this build",
			)))
		},

		_ => None,
	}
}
