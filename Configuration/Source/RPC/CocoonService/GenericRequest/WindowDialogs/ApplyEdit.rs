//! # WindowDialogs::ApplyEdit: ask the editor to apply edits
//!
//! ## What this is
//!
//! Emits `sky://editor/applyEdits` with the document URI and the edit list.
//!
//! ## What it refuses
//!
//! - A delivery that failed silently: the emit result is checked, so an
//!   `sky://editor/applyEdits` the editor never received is returned as
//!   JSON-RPC error -32000 instead of `{ "success": true }`.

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

	let Edits = M!(
		Params
			|> Key("edits")
			|> Clone
			|> Or(json!([]))
	);

	match Environment
		.ApplicationHandle
		.emit("sky://editor/applyEdits", json!({ "uri": URI, "edits": Edits }))
	{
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
				format!("editor.applyEdits: {}", Error),
			)
		},
	}
}
