//! # WindowDialogs::CreateWebviewPanel: create a webview panel
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://webview/create` with `{handle, preserveFocus, title,
//!   viewColumn, viewType}` and replies `{ "handle": <Handle> }`.
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"webview.createPanel: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `handle` is the current Unix time in milliseconds; two panels created in
//!   the same millisecond receive the same handle.
//! - `handle` falls back to `0` when the clock precedes the epoch.
//! - Missing `viewType` or `title` defaults to `""`; missing `preserveFocus`
//!   defaults to `false` (mechanism: `Or`).
//! - A missing `viewColumn` is sent as JSON `null`.

use serde_json::{Value, json};

use tauri::Emitter;

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Emit `sky://webview/create` and return the time-based handle.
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
			"preserveFocus": M!(Params |> Key("preserveFocus") |> Flagged |> Or(false)),
			"title": Title,
			"viewColumn": M!(Params |> Key("viewColumn")),
			"viewType": ViewType,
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
