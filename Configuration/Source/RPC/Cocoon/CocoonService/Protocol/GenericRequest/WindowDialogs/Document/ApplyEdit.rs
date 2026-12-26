//! # WindowDialogs::Document::ApplyEdit: ask the editor to apply edits
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://editor/applyEdits` with `{edits, uri}` and replies `{
//!   "success": true }`.
//! - `MUST` treat a missing `edits` as `[]` (mechanism: `Or`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"editor.applyEdits: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Text_Nested`).
//! - Delivery only: does not wait for the editor to apply the edits.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emit `sky://editor/applyEdits` for the requested URI and edit list.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let URI = M!(Text_Nested(Params, "uri")).to_string();

	match crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,
		"sky://editor/applyEdits",
		json!({ "edits": M!(
		Params
			|> Key("edits")

			|> Clone
			|> Or(json!([]))
	), "uri": URI }),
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
				format!("editor.applyEdits: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
