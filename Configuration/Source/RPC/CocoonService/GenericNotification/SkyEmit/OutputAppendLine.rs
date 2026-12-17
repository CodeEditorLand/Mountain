//! # SkyEmit::OutputAppendLine: append one complete line
//!
//! ## What this is
//!
//! Records the line against its channel and emits `sky://output/append`
//! directly, bypassing the coalescer because the caller already has a whole
//! line.
//!
//! ## What it refuses
//!
//! - An unrecorded line: `RecordAppend` runs before the emit, so the channel
//!   keeps the text even if the renderer is behind.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Channel = M!(Params |> Key("channel") |> Texted |> Or("") |> Genic);

	let Line = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	let Text = format!("{}\n", Line);

	super::OutputAppend::RecordAppend(Environment, &Channel, &Text);

	if crate::Vine::Server::Notification::OutputChannelCoalesce::Fn(
		&Environment.ApplicationHandle,
		Channel.clone(),
		Text.clone(),
	) {
		return;
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/append",
		json!({ "channel": Channel, "text": Text }),
	);
}
