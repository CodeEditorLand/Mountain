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

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::ArgString;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = ArgString(&Arguments, 0);

	let Text = ArgString(&Arguments, 1);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputAppend.AsStr(),
		json!({ "channel": ChannelName, "text": Text }),
	);

	Ok(Value::Null)
}
