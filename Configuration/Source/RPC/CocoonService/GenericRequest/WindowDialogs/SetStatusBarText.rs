//! # WindowDialogs::SetStatusBarText: update a status bar item
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://statusbar/update` with `{id, text}` and replies `{ "success":
//!   true }`.
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"statusbar.setText: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing `itemId` or `text` defaults to `""` (mechanism: `Or`).
//! - Delivery only: does not check that the item exists.

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Emit `sky://statusbar/update` for the requested item and text.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ItemID = M!(Params |> Key("itemId") |> Texted |> Or("") |> Genic);

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	match Environment
		.ApplicationHandle
		.emit("sky://statusbar/update", json!({ "id": ItemID, "text": Text }))
	{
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
				format!("statusbar.setText: {}", Error),
			)
		},
	}
}
