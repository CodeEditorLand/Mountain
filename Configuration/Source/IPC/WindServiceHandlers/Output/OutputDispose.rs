//! # Mountain::IPC::WindServiceHandlers::Output::OutputDispose
//!
//! ## What this is
//!
//! Disposes an output channel: emits `sky://output/dispose` with `{channel}`
//! so Sky removes it from its drop-down and frees the buffer.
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
		SkyEvent::Enum::OutputDispose.AsStr(),
		json!({ "channel": ChannelName }),
	);

	Ok(Value::Null)
}
