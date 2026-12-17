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
	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	let Message =
		M!(Params |> Key("message") |> Texted |> Map(|S| S.to_string()));

	let Increment = M!(Option_Float(Params, "increment"));

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://progress/update",
		json!({ "id": ID, "message": Message, "increment": Increment }),
	);
}
