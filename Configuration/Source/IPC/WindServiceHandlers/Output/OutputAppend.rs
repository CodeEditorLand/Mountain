//! # Mountain::IPC::WindServiceHandlers::Output::OutputAppend
//!
//! ## What this is
//!
//! Appends text to an output channel: emits `sky://output/append` with
//! `{channel, text}` so Sky's panel mounts it into the scroll buffer.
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

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputAppend.AsStr(),
		json!({ "channel": ChannelName, "text": Text }),
	);

	Ok(Value::Null)
}
