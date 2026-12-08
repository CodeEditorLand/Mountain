//! # WindowDialogs::OpenExternal: hand a URL to the system
//!
//! ## What this is
//!
//! Emits `sky://native/openExternal` with the URL taken from a bare string or a
//! `url` field, then replies `{ "success": true }`.
//!
//! ## What it refuses
//!
//! - A delivery that failed silently: the emit result is checked, so a URL the
//!   shell never received is returned as JSON-RPC error -32000 instead of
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
	let Url = Params
		.as_str()
		.or_else(|| Params.get("url").and_then(|V| V.as_str()))
		.unwrap_or("")
		.to_string();

	match 	Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": Url })) {
		Ok(()) => super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true })),

		Err(Error) => super::super::FileSystem::Err::Fn(
			RequestID,
			-32000,
			format!("native.openExternal: {}", Error),
		),

	super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true }))
}
