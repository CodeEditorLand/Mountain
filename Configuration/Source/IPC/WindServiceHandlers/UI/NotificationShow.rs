//! # Mountain::IPC::WindServiceHandlers::UI::NotificationShow
//!
//! ## What this is
//!
//! Wire method `notification:show`: mints a sequential `notification-N` id
//! (via `Utilities::NewID::Fn("notification")`) and emits Sky
//! `NotificationShow` with `{id, message, severity (default "info"), actions}`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored; the id is still returned.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use Common::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::{
	JSONValueHelpers::{ArgString, ArgStringOr, ArgVal},
	NewID,
};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Message = ArgString(&Arguments, 0);

	let Severity = ArgStringOr(&Arguments, 1, "info");

	let Actions = {
		let V = ArgVal(&Arguments, 2);

		if V.is_null() { json!([]) } else { V }
	};

	let ID = NewID::Fn("notification");

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::NotificationShow.AsStr(),
		json!({
			"id": ID,
			"message": Message,
			"severity": Severity,
			"actions": Actions,
		}),
	);

	Ok(json!(ID))
}
