//! # WindowDialogs::SaveAll: save every dirty document
//!
//! ## What this is
//!
//! Emits `sky://editor/saveAll`, carrying whether untitled documents are
//! included.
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
	let IncludeUntitled = Params
		.get("includeUntitled")
		.and_then(|V| V.as_bool())
		.unwrap_or(false);

	match Environment.ApplicationHandle.emit(
		"sky://editor/saveAll",
		json!({ "includeUntitled": IncludeUntitled }),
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
				format!("editor.saveAll: {}", Error),
			)
		},
	}
}
