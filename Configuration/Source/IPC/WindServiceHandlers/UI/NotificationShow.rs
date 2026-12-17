//! # Mountain::IPC::WindServiceHandlers::UI::NotificationShow
//!
//! ## What this is
//!
//! Wire method `notification:show`: mints a sequential `notification-N` id and
//! emits Sky `NotificationShow` with `{id, message, severity (default "info"),
//! actions}`; `NewID` lives here because `Fn` alone reads it.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored; the id is still returned.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	arg_string,
	arg_string_or,
	arg_val,
};

fn NewID() -> String {
	use std::sync::atomic::{AtomicU64, Ordering};

	static Sequence:AtomicU64 = AtomicU64::new(1);

	format!("notification-{}", Sequence.fetch_add(1, Ordering::Relaxed))
}

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Message = arg_string(&Arguments, 0);

	let Severity = arg_string_or(&Arguments, 1, "info");

	let Actions = {
		let V = arg_val(&Arguments, 2);

		if V.is_null() { json!([]) } else { V }
	};

	let ID = NewID();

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
