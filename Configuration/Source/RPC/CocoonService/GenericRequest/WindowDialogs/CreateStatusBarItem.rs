//! # WindowDialogs::CreateStatusBarItem: create a status bar item
//!
//! ## What this is
//!
//! Emits `sky://statusbar/set-entry` with the item's id, text and tooltip, and
//! returns the id it created.
//!
//! ## What it refuses
//!
//! - A delivery that failed silently: the emit result is checked, so a message
//!   the renderer never received comes back as JSON-RPC error -32000 instead of
//!   `{ "success": true }`.

use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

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
