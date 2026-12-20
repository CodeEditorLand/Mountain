//! # WindowDialogs::CreateStatusBarItem: create a status bar item
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   emits `sky://statusbar/set-entry` with `{id, text, tooltip}` and replies
//!   `{ "itemId": <Id> }`.
//! - Refuses a failed emit: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"statusbar.createItem: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing `id`, `text` or `tooltip` defaults to `""` (mechanism: `Or`).
//! - Delivery only: the item id is echoed back without renderer confirmation.

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Emit `sky://statusbar/set-entry` and echo the item id.
pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	let Tooltip = M!(Params |> Key("tooltip") |> Texted |> Or("") |> Genic);

	match Environment.ApplicationHandle.emit(
		"sky://statusbar/set-entry",
		json!({ "id": ID, "text": Text, "tooltip": Tooltip }),
	) {
		Ok(()) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({ "itemId": ID }),
			)
		},

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("statusbar.createItem: {}", Error),
			)
		},
	}
}
