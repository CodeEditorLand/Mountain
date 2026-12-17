//! # Mountain::IPC::WindServiceHandlers::UI::ProgressReport
//!
//! ## What this is
//!
//! Wire method `progress:report`: emits Sky `ProgressReport` with
//! `{id, increment, message}` from arguments 0–2.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `null` returned.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	arg_f64,
	arg_string,
};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ID = arg_string(&Arguments, 0);

	let Increment = arg_f64(&Arguments, 1);

	let Message = arg_string(&Arguments, 2);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::ProgressReport.AsStr(),
		json!({
			"id": ID,
			"increment": Increment,
			"message": Message,
		}),
	);

	Ok(Value::Null)
}
