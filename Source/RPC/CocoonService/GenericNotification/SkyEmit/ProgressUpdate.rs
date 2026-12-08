//! # SkyEmit::ProgressUpdate: advance a progress report
//!
//! ## What this is
//!
//! Emits `sky://progress/update` carrying the new message and increment for an
//! open report.
//!
//! ## What it refuses
//!
//! - A dropped update: a missing field defaults and the event still fires, so
//!   the renderer never shows a stale percentage.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Message =
		Params.get("message").and_then(|V| V.as_str()).map(|S| S.to_string());

	let Increment = Params.get("increment").and_then(|V| V.as_f64());

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://progress/update",
		json!({ "id": ID, "message": Message, "increment": Increment }),
	);
}
