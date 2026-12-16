//! Show an output channel panel. Emits `sky://output/show`; Sky
//! brings the panel to the front and focuses it.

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
		SkyEvent::Enum::OutputShow.AsStr(),
		json!({ "channel": ChannelName }),
	);

	Ok(Value::Null)
}
