//! # SkyEmit::WebviewPostMessage: post into a webview panel
//!
//! ## What this is
//!
//! Emits `sky://webview/message` carrying the panel id and the payload, so the
//! renderer delivers it to the panel's page.
//!
//! ## What it refuses
//!
//! - A dropped message: the fields default and the event still fires, so the
//!   renderer is told a message arrived even when the payload is empty.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let PanelID = Params
		.get("panelId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Method =
		Params.get("method").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let MsgParams = Params.get("params").cloned().unwrap_or(Value::Null);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://webview/message",
		json!({ "panelId": PanelID, "method": Method, "params": MsgParams }),
	);
}
