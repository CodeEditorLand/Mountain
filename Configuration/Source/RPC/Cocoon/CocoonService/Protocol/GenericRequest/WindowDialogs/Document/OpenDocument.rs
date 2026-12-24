//! # WindowDialogs::Document::OpenDocument: open a document
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://editor/openDocument` with `{uri, viewColumn}` and replies `{
//!   "success": true }`.
//! - `MUST` accept the object shape `{uri, viewColumn}` and the positional
//!   shape `[uri, viewColumn]` (mechanism: `Parameters::Uri_At::Fn` /
//!   `Parameters::At::Fn`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"editor.openDocument: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Text_Nested` /
//!   `Parameters::Uri_At::Fn`).
//! - A missing or non-integer `viewColumn` is sent as JSON `null` (mechanism:
//!   `Signed`).

/// Emit `sky://editor/openDocument` for the requested URI and view column.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Positional = Params.is_array();

	let URI = match Positional {
		true => super::super::super::Parameters::Uri_At::Fn(&Params, 0),

		false => M!(Text_Nested(Params, "uri")).to_string(),
	};

	let ViewColumn = match Positional {
		true => {
			super::super::super::Parameters::At::Fn(&Params, "viewColumn", 1)
				.and_then(Value::as_i64)
		},

		false => M!(Signed(Params, "viewColumn")),
	};

	match Environment.ApplicationHandle.emit(
		"sky://editor/openDocument",
		json!({ "uri": URI, "viewColumn": ViewColumn }),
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
				format!("editor.openDocument: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
