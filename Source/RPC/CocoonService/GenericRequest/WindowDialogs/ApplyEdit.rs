//! # WindowDialogs::ApplyEdit: ask the editor to apply edits
//!
//! ## What this is
//!
//! Emits `sky://editor/applyEdits` with the document URI and the edit list.
//!
//! ## What it refuses
//!
//! - Nothing about delivery: the emit result is discarded, so this reply does
//!   not confirm that the editor applied the edits - a caller must not read it
//!   as one.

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

	let Edits = Params.get("edits").cloned().unwrap_or(json!([]));

	let _ = Environment
		.ApplicationHandle
		.emit("sky://editor/applyEdits", json!({ "uri": URI, "edits": Edits }));

	super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true }))
}
