//! Dispose of an output channel. Emits `sky://output/dispose` with
//! `{channel}` so Sky can remove the channel from its drop-down and
//! free the buffer.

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
		SkyEvent::Enum::OutputDispose.AsStr(),
		json!({ "channel": ChannelName }),
	);

	Ok(Value::Null)
}
