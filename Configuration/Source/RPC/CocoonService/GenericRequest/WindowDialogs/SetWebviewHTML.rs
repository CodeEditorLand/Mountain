//! # WindowDialogs::SetWebviewHTML: replace a webview's HTML
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://webview/set-html` with `{handle, html}` and replies `{
//!   "success": true }`.
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"webview.setHtml: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing or non-integer `handle` defaults to `0` (mechanism: `Numbered` +
//!   `Or`).
//! - A missing `html` defaults to `""` (mechanism: `Or`).
//! - Delivery only: does not check that the handle exists.

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Emit `sky://webview/set-html` for the requested handle and HTML.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Handle = M!(Params |> Key("handle") |> Numbered |> Or(0));

	let HTMLString = M!(Params |> Key("html") |> Texted |> Or("") |> Genic);

	match Environment.ApplicationHandle.emit(
		"sky://webview/set-html",
		json!({ "handle": Handle, "html": HTMLString }),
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
				format!("webview.setHtml: {}", Error),
			)
		},
	}
}
