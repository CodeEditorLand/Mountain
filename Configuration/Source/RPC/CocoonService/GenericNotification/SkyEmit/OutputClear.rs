//! # SkyEmit::OutputClear: empty an output channel
//!
//! ## What this is
//!
//! Emits `sky://output/clear` for the channel the extension named, so the
//! renderer discards what it had shown.
//!
//! ## What it refuses
//!
//! - A dropped clear: a missing channel id defaults to an empty string and the
//!   event still fires, so the renderer is told the channel was cleared rather
//!   than left showing stale text.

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
			Entry.Clear();
		},

		None => {},
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/clear",
		json!({ "channel": Channel }),
	);
}
