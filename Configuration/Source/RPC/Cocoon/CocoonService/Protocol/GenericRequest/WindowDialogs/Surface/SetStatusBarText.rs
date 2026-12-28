//! # WindowDialogs::Surface::SetStatusBarText: update a status bar item
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://statusbar/update` with `{id, text}` and replies `{ "success":
//!   true }`.
//! - `MUST` accept the object shape `{itemId, text}` and the positional shape
//!   `[itemId, text]` (mechanism: `Parameters::Text::Fn`).
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"statusbar.setText: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing `itemId` or `text` defaults to `""` (mechanism:
//!   `Parameters::Text::Fn`).
//! - Delivery only: does not check that the item exists.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts a failed emit as a bounded gap under
//!   `ReactorBestEffort`; the returned `-32000` error is unchanged.

/// Emit `sky://statusbar/update` for the requested item and text.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	match crate::IPC::SkyEmit::LogSkyEmit(
		&Environment.ApplicationHandle,

		"sky://statusbar/update",

		json!({ "id": super::super::super::Parameters::Text::Fn(&Params, "itemId", 0), "text": super::super::super::Parameters::Text::Fn(&Params, "text", 1) }),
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

				format!("statusbar.setText: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
