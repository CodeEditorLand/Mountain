//! # WindowDialogs::ShowTextDocument: open a document in a view column
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://editor/openDocument` with `{preserveFocus, uri, viewColumn}`
//!   and replies `{ "success": true }`.
//! - `MUST` accept the MainThread positional shape `[uri, options]` and the
//!   object shape `{uri, viewColumn, preserveFocus}` (mechanism: `match` on
//!   `Params`).
//! - `MUST` add `2` to the object-shape `viewColumn` before emitting
//!   (mechanism: `Map`); the positional `options.viewColumn` is passed through
//!   unchanged because it is already a VS Code `ViewColumn`.
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"editor.showTextDocument: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not place the cursor or select a range; only the document URI, view
//!   column and focus flag are sent.
//! - A missing `uri` defaults to `""` (mechanism: `Text_Nested` /
//!   `Parameters::Uri_At`).
//! - A missing or non-integer `viewColumn` stays `None` and is sent as JSON
//!   `null` (mechanism: `Signed`).
//! - A missing or non-boolean `preserveFocus` defaults to `false` (mechanism:
//!   `Flagged` + `Or`).

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Emit `sky://editor/openDocument` with the shifted view column.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Positional = Params.is_array();

	let URI = match Positional {
		true => super::super::Parameters::Uri_At(&Params, 0),

		false => M!(Text_Nested(Params, "uri")).to_string(),
	};

	let ViewColumn = match Positional {
		true => {
			super::super::Parameters::At(&Params, "viewColumn", 1)
				.and_then(|Options| Options.get("viewColumn"))
				.and_then(Value::as_i64)
		},

		false => M!(Params |> Key("viewColumn") |> Signed |> Map(|N| N + 2)),
	};

	let PreserveFocus = match Positional {
		true => {
			super::super::Parameters::At(&Params, "preserveFocus", 1)
				.and_then(|Options| Options.get("preserveFocus"))
				.and_then(Value::as_bool)
				.unwrap_or(false)
		},

		false => M!(Params |> Key("preserveFocus") |> Flagged |> Or(false)),
	};

	match Environment.ApplicationHandle.emit(
		"sky://editor/openDocument",

		json!({ "preserveFocus": PreserveFocus, "uri": URI, "viewColumn": ViewColumn }),
	) {
		Ok(()) => super::super::FileSystem::Ok::Fn(RequestID, &json!({ "success": true })),

		Err(Error) => super::super::FileSystem::Err::Fn(
			RequestID,

			-32000,

			format!("editor.showTextDocument: {}", Error),
		),
	}
}
