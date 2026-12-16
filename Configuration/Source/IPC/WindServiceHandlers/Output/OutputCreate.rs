//! Create a named output channel. Returns `{ channelName }` as the handle
//! and emits `sky://output/create` so Sky's `InstallEditorAndOutput.ts`
//! can add the channel to its in-memory `OutputChannels` map and make
//! it selectable in the Output panel drop-down.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::dev_log;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = (Arguments)
		.get(0)
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("Output")
		.to_string();

	dev_log!("output", "output:create channel='{}'", ChannelName);

	// Notify Sky to register the channel in the Output panel.
	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.emit(
				"sky://output/create",
				json!({ "id": ChannelName, "name": ChannelName }),
			);
		},

		None => {},
	}

	Ok(json!({ "channelName": ChannelName }))
}
