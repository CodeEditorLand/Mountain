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
	let ViewType = M!(Params |> Key("viewType") |> Texted |> Or("") |> Genic);

	let Title = M!(Params |> Key("title") |> Texted |> Or("") |> Genic);

	let Handle = M!(
		std::time::SystemTime::now()
			|> Since(std::time::UNIX_EPOCH)
			|> Ok
			|> Map(|D| D.as_millis() as u64)
			|> Default
	);

	match Environment.ApplicationHandle.emit(
		"sky://webview/create",
		json!({
			"handle": Handle,
			"viewType": ViewType,
			"title": Title,
			"viewColumn": M!(Params |> Key("viewColumn")),
			"preserveFocus": M!(Params |> Key("preserveFocus") |> Flagged |> Or(false)),
		}),
	) {
		Ok(()) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({ "handle": Handle }),
			)
		},

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("webview.createPanel: {}", Error),
			)
		},
	}
}
