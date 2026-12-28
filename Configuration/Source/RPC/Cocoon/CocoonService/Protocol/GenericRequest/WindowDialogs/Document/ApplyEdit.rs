//! # WindowDialogs::Document::ApplyEdit: ask the editor to apply a workspace edit
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   normalizes `Params` through `PayloadOf::Fn` into the WorkspaceEdit payload
//!   Sky's `sky://workspace/applyEdit` handler consumes, awaits that round-trip
//!   through `Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest`,
//!   and replies `{ "success": <applied> }` where `<applied>` is the renderer's
//!   boolean result (`false` when Sky refuses the edit or returns a non-boolean
//!   reply).
//! - `MUST` await the renderer reply: an awaited extension `applyEdit` must not
//!   resolve before Sky reports whether the edit was applied (mechanism:
//!   `SendUserInterfaceRequest::Fn` + `.await`).
//! - Refuses a relay failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"editor.applyEdits: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Payload normalization covers the Relay positional shape `[edit,
//!   metadata?]`, a WorkspaceEdit object (`edits`/`_edits`/ `fileEdits`), a `{
//!   edit }` wrapper and the legacy single-resource `{ uri|resource,
//!   edits|textEdits }` shape; `metadata` is not forwarded.
//! - Waits up to the `SendUserInterfaceRequest` 300-second timeout; a renderer
//!   that never answers becomes a relay failure, not a success.
//! - Does not apply edits itself and does not verify which file operations Sky
//!   performed beyond the boolean it reports.

/// Normalizes generic `applyEdit` parameters into the payload Sky expects.
mod PayloadOf;

/// Awaits Sky's `sky://workspace/applyEdit` round-trip and returns its boolean.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Payload = PayloadOf::Fn(&Params);

	match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
		Environment,

		"sky://workspace/applyEdit",

		Payload,
	)
	.await
	{
		Ok(Reply) => {
			let Applied = Reply.as_bool().unwrap_or(false);

			super::super::super::FileSystem::Ok::Fn(
				RequestID,

				&json!({ "success": Applied }),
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
