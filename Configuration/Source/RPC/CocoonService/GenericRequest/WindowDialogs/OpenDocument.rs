//! # WindowDialogs::OpenDocument: open a document
//!
//! ## What this is
//!
//! Emits `sky://editor/openDocument` with the document URI and the requested
//! view column.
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
	let URI = M!(Text_Nested(Params, "uri")).to_string();

	let ViewColumn = M!(Signed(Params, "viewColumn"));

	match Environment.ApplicationHandle.emit(
		"sky://editor/openDocument",
		json!({ "uri": URI, "viewColumn": ViewColumn }),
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
				format!("editor.openDocument: {}", Error),
			)
		},
	}
}
