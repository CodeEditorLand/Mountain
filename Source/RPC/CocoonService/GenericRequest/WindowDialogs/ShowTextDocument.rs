//! # WindowDialogs::ShowTextDocument: open a document and place the cursor
//!
//! ## What this is
//!
//! Emits `sky://editor/openDocument` with the URI, view column and whether
//! focus is preserved.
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
	let URI = Params
		.get("uri")
		.and_then(|V| V.get("value").or(Some(V)))
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let ViewColumn =
		Params.get("viewColumn").and_then(|V| V.as_i64()).map(|N| N + 2);

	let PreserveFocus =
		Params.get("preserveFocus").and_then(|V| V.as_bool()).unwrap_or(false);

	match Environment.ApplicationHandle.emit(
		"sky://editor/openDocument",

		json!({ "uri": URI, "viewColumn": ViewColumn, "preserveFocus": PreserveFocus }),
	) {
		Ok(()) => super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true })),

		Err(Error) => super::super::FileSystem::Err::Fn(
			RequestID,

			-32000,

			format!("editor.showTextDocument: {}", Error),
		),
	}
}
