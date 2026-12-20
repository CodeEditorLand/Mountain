//! # WindowDialogs::ShowTextDocument: open a document in a view column
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://editor/openDocument` with `{preserveFocus, uri, viewColumn}`
//!   and replies `{ "success": true }`.
//! - `MUST` add `2` to the requested `viewColumn` before emitting (mechanism:
//!   `Map`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"editor.showTextDocument: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not place the cursor or select a range; only the document URI, view
//!   column and focus flag are sent.
//! - A missing `uri` defaults to `""` (mechanism: `Text_Nested`).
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
	let URI = M!(Text_Nested(Params, "uri")).to_string();

	let ViewColumn =
		M!(Params |> Key("viewColumn") |> Signed |> Map(|N| N + 2));

	let PreserveFocus =
		M!(Params |> Key("preserveFocus") |> Flagged |> Or(false));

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
