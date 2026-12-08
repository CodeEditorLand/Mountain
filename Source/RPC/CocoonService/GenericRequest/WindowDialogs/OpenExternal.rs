//! # WindowDialogs::OpenExternal: hand a URL to the system
//!
//! ## What this is
//!
//! Emits `sky://native/openExternal` with the URL taken from a bare string or a
//! `url` field, then replies `{ "success": true }`.
//!
//! ## What it refuses
//!
//! - Nothing about delivery: the emit result is discarded and the reply is
//!   always `success: true`, so a URL the system refused still reads as opened.
//!   The reply acknowledges the request, not the outcome.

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

	let _ = Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": Url }));

	super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true }))
}
