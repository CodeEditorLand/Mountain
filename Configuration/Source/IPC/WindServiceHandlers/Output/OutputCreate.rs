//! # Mountain::IPC::WindServiceHandlers::Output::OutputCreate
//!
//! ## What this is
//!
//! Wire method `output:create`: creates a named output channel (default
//! `"Output"`), returns `{ channelName }` and emits `sky://output/create` so
//! Sky's `InstallEditorAndOutput.ts` registers the channel in its
//! `OutputChannels` map and the Output panel drop-down.
//!
//! ## What it refuses
//!
//! - A missing `main` window: no event is emitted; the handle is still
//!   returned.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::dev_log;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ChannelName =
		M!(Arguments |> Key(0) |> Texted |> Or("Output") |> Genic);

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
