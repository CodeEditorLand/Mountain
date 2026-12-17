//! # Mountain::IPC::WindServiceHandlers::Output::OutputAppendLine
//!
//! ## What this is
//!
//! Appends a line (`text + "\n"`) to an output channel via
//! `sky://output/append`; twin of `OutputAppend` with the newline pre-applied.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `null` returned.

use CommonLibrary::IPC::SkyEvent;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_string;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = arg_string(&Arguments, 0);

	let Text = arg_string(&Arguments, 1);

	let Line = format!("{}\n", Text);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputAppend.AsStr(),
		json!({ "channel": ChannelName, "text": Line }),
	);

	Ok(Value::Null)
}
