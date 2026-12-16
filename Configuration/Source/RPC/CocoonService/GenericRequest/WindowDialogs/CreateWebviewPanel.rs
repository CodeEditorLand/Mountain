//! # WindowDialogs::CreateWebviewPanel: create a webview panel
//!
//! ## What this is
//!
//! Emits the panel creation with its view type, title and a handle derived from
//! the current time, and returns the handle to the caller.
//!
//! ## What it refuses
//!
//! - A handle from a clock: the identifier is the current time in milliseconds,
//!   so two panels created in the same millisecond would receive the same
//!   handle.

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
	let ViewType = Params
		.get("viewType")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Title =
		Params.get("title").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Handle = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	match Environment.ApplicationHandle.emit(
		"sky://webview/create",

		json!({
			"handle": Handle,
			"viewType": ViewType,
			"title": Title,
			"viewColumn": Params.get("viewColumn"),
			"preserveFocus": Params.get("preserveFocus").and_then(|V| V.as_bool()).unwrap_or(false),
		}),
	) {
		Ok(()) => super::super::FileSystem::Ok::Fn(RequestID, &json!({ "handle": Handle })),

		Err(Error) => super::super::FileSystem::Err::Fn(
			RequestID,

			-32000,

			format!("webview.createPanel: {}", Error),
		),
	}
}
