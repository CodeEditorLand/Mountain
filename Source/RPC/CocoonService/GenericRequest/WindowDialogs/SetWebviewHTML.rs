//! # WindowDialogs::SetWebviewHTML: replace a webview's HTML
//!
//! ## What this is
//!
//! Emits `sky://webview/set-html` with the webview handle and the new HTML.
//!
//! ## What it refuses
//!
//! - A delivery that failed silently: the emit result is checked, so a message
//!   the renderer never received comes back as JSON-RPC error -32000 instead of
//!   `{ "success": true }`.

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Handle = Params.get("handle").and_then(|V| V.as_u64()).unwrap_or(0);

	let HTMLString =
		Params.get("html").and_then(|V| V.as_str()).unwrap_or("").to_string();

	match Environment.ApplicationHandle.emit(
		"sky://webview/set-html",
		json!({ "handle": Handle, "html": HTMLString }),
	) {
		Ok(()) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({ "success": true }),
			)
		},

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("webview.setHtml: {}", Error),
			)
		},
	}
}
