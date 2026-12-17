//! # Mountain::IPC::WindServiceHandlers::Output::OutputClear
//!
//! ## What this is
//!
//! Clears an output channel: emits `sky://output/clear` with the channel name
//! so Sky drops its scroll buffer.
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
		SkyEvent::Enum::OutputClear.AsStr(),
		json!({ "channel": ChannelName }),
	);

	Ok(Value::Null)
}
