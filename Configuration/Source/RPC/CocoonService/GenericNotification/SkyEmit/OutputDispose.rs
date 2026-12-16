//! # SkyEmit::OutputDispose: retire an output channel
//!
//! ## What this is
//!
//! Emits `sky://output/dispose` for the channel being closed, so the renderer
//! removes it from the panel list.
//!
//! ## What it refuses
//!
//! - A dropped disposal: a missing id defaults to an empty string and the event
//!   still fires, so a closed channel never lingers in the renderer.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	Environment.ApplicationState.Feature.OutputChannels.Remove(&Channel);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/dispose",
		json!({ "channel": Channel }),
	);
}
