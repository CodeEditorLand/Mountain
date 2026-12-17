//! # Mountain::IPC::WindServiceHandlers::UI::NotificationUpdateProgress
//!
//! ## What this is
//!
//! Wire method `notification:updateProgress`: emits Sky
//! `NotificationProgressUpdate` with `{id, increment, message}` from arguments
//! 0–2.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `null` returned.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	ArgF64,
	ArgString,
};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ID = ArgString(&Arguments, 0);

	let Increment = ArgF64(&Arguments, 1);

	let Message = ArgString(&Arguments, 2);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::NotificationProgressUpdate.AsStr(),
		json!({
			"id": ID,
			"increment": Increment,
			"message": Message,
		}),
	);

	Ok(Value::Null)
}
