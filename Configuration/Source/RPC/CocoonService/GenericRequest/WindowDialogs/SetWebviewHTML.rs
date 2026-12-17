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
	let Handle = M!(Params |> Key("handle") |> Numbered |> Or(0));

	let HTMLString = M!(Params |> Key("html") |> Texted |> Or("") |> Genic);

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
