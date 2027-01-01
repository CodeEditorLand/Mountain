//! # WindowDialogs::Surface::SetWebviewHTML: replace a webview's HTML
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://webview/set-html` with `{handle, html}` and replies `{
//!   "success": true }`.
//! - `MUST` preserve a string or numeric `handle` verbatim: workbench webview
//!   panels use UUID string handles and the Sky bridge keys its registry by the
//!   exact value (mechanism: `Value` match).
//! - `MUST` accept the object shape `{handle, html}` and the MainThread
//!   positional shape `[handle, html]` (mechanism: `Parameters::At::Fn` /
//!   `Parameters::Text::Fn`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"webview.setHtml: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing or non-string/non-number `handle` defaults to `0`.
//! - A missing `html` defaults to `""` (mechanism: `Or`).
//! - Delivery only: does not check that the handle exists.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emit `sky://webview/set-html` for the requested handle and HTML.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	// Handles are opaque values: stock VS Code mints UUID strings for webview
	// panels, while older callers send a numeric timestamp. Coercing a string
	// through `Numbered` would collapse every UUID panel to handle `0` and the
	// Sky bridge could never find the panel.
	let Handle =
		match super::super::super::Parameters::At::Fn(&Params, "handle", 0) {
			Some(Value::String(Text)) => Value::String(Text.clone()),

			Some(Value::Number(Number)) => Value::Number(Number.clone()),

			_ => Value::Number(0.into()),
		};

	match crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,

		"sky://webview/set-html",

		json!({ "handle": Handle, "html": super::super::super::Parameters::Text::Fn(&Params, "html", 1) }),
	) {
		Ok(()) => {
			super::super::super::FileSystem::Ok::Fn(
				RequestID,

				&json!({ "success": true }),
			)
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				format!("webview.setHtml: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
