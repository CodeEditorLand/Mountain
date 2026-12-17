//! # Mountain::IPC::WindServiceHandlers::Output::OutputShow
//!
//! ## What this is
//!
//! Shows an output channel panel: emits `sky://output/show` so Sky brings the
//! panel to the front and focuses it.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `null` returned.

use CommonLibrary::IPC::SkyEvent;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let ChannelName = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	let _ = ApplicationHandle.emit(
		SkyEvent::Enum::OutputShow.AsStr(),
		json!({ "channel": ChannelName }),
	);

	Ok(Value::Null)
}
