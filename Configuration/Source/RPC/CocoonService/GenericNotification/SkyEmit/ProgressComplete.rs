//! # SkyEmit::ProgressComplete: close a progress report
//!
//! ## What this is
//!
//! Emits `sky://progress/complete` carrying the report id, so the renderer
//! retires the progress entry the extension opened.
//!
//! ## What it refuses
//!
//! - A dropped call: a missing `id` defaults to an empty string and the event
//!   still fires, so a completion is never silently lost.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://progress/complete",
		json!({ "id": ID }),
	);
}
