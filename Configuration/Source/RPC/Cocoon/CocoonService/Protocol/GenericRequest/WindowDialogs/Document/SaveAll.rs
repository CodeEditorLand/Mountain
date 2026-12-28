//! # WindowDialogs::Document::SaveAll: save every dirty document
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://editor/saveAll` with `{includeUntitled}` and replies the
//!   boolean `true`, matching `MainThreadWorkspaceShape.$saveAll`'s
//!   `Promise<boolean>` contract.
//! - `MUST` accept the object shape `{includeUntitled}` and the positional
//!   shape `[includeUntitled]` (mechanism: `Parameters::Flag::Fn`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"editor.saveAll: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing or non-boolean `includeUntitled` defaults to `false` (mechanism:
//!   `Flagged` + `Or` / `Parameters::Flag::Fn`).
//! - Delivery only: does not wait for documents to be written.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emit `sky://editor/saveAll` with the include-untitled flag.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	match crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,

		"sky://editor/saveAll",

		json!({ "includeUntitled": super::super::super::Parameters::Flag::Fn(&Params, "includeUntitled", 0) }),
	) {
		Ok(()) => {
			super::super::super::FileSystem::Ok::Fn(RequestID, &json!(true))
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				format!("editor.saveAll: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
