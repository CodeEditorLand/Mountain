//! Model + textFile command router when `DocumentService` is compiled out.
//!
//! The handlers and their command names are behind
//! `#[LandRail::when("Capability/DocumentService")]`; this module is the
//! fallback: every document command is refused by name rather than disappearing
//! into a silent `Ok(Value::Null)`.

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
		"textFile:read"
		| "textFile:write"
		| "model:open"
		| "model:close"
		| "model:get"
		| "model:getAll"
		| "model:updateContent"
		| "text:open" => {
			Some(Err(String::from(
				"capability `DocumentService` is not compiled in this build",
			)))
		},

		_ => None,
	}
}
