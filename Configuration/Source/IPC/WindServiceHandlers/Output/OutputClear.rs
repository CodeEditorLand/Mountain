//! Clear an output channel. Emits `sky://output/clear` with the
//! channel name; Sky drops the channel's scroll buffer.

use FactoryMacro::T;
use CommonLibrary::IPC::SkyEvent;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = T!(Texted(Arguments, 0, "")).to_string();

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputClear.AsStr(),
		json!({ "channel": ChannelName }),
	);

	Ok(Value::Null)
}
