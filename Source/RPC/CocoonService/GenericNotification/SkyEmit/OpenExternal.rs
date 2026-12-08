//! # SkyEmit::OpenExternal: open a URL in the system browser
//!
//! ## What this is
//!
//! Emits `sky://native/openExternal` carrying the URL, so the renderer hands it
//! to the platform rather than the extension shelling out.
//!
//! ## What it refuses
//!
//! - A dropped request: a missing `url` defaults to an empty string and the
//!   event still fires, so the renderer decides what to do instead of the call
//!   vanishing.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let URLString =
		Params.get("url").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": URLString }));
}
