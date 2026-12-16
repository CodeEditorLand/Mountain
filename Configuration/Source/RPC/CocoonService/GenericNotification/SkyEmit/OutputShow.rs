//! # SkyEmit::OutputShow: reveal an output channel
//!
//! ## What this is
//!
//! Emits `sky://output/show`, asking the renderer to bring the named channel to
//! the front.
//!
//! ## What it refuses
//!
//! - A dropped reveal: a missing id defaults to an empty string and the event
//!   still fires, so the request reaches the renderer and it decides.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	match Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.lock()
		.get_mut(&Channel)
	{
		Some(Entry) => {
			Entry.SetVisibility(true);
		},

		None => {},
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/show",
		json!({ "channel": Channel }),
	);
}
