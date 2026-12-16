//! Clear an output channel. Emits `sky://output/clear` with the
//! channel name; Sky drops the channel's scroll buffer.

use CommonLibrary::IPC::SkyEvent;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = (Arguments)
		.get(0)
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputClear.AsStr(),
		json!({ "channel": ChannelName }),
	);

	Ok(Value::Null)
}
