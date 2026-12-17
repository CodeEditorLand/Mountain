//! # SkyEmit::WebviewDispose: tear down a webview panel
//!
//! ## What this is
//!
//! Emits `sky://webview/dispose` carrying the panel id, so the renderer removes
//! the panel the extension closed.
//!
//! ## What it refuses
//!
//! - A dropped call: a missing `panelId` defaults to an empty string and the
//!   event still fires, so a panel teardown is never silently lost.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let PanelID = M!(Params |> Key("panelId") |> Texted |> Or("") |> Genic);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://webview/dispose",
		json!({ "panelId": PanelID }),
	);
}
