//! # WindowDialogs::Surface::CreateStatusBarItem: create a status bar item
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://statusbar/set-entry` with `{id, text, tooltip}` and replies
//!   `{ "itemId": <ID> }`.
//! - `MUST` accept the object shape `{id, text, tooltip}` and the positional
//!   shape `[id, text, tooltip]` (mechanism: `Parameters::Text::Fn`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"statusbar.createItem: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing `id`, `text` or `tooltip` defaults to `""` (mechanism:
//!   `Parameters::Text::Fn`).
//! - Delivery only: the item id is echoed back without renderer confirmation.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Emit `sky://statusbar/set-entry` and echo the item id.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let ID = super::super::super::Parameters::Text::Fn(&Params, "id", 0);

	let Text = super::super::super::Parameters::Text::Fn(&Params, "text", 1);

	match crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,

		"sky://statusbar/set-entry",

		json!({ "id": ID, "text": Text, "tooltip": super::super::super::Parameters::Text::Fn(&Params, "tooltip", 2) }),
	) {
		Ok(()) => {
			super::super::super::FileSystem::Ok::Fn(
				RequestID,

				&json!({ "itemId": ID }),
			)
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				format!("statusbar.createItem: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
