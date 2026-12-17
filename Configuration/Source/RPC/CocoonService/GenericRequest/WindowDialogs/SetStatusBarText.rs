//! # WindowDialogs::SetStatusBarText: update a status bar item
//!
//! ## What this is
//!
//! Emits `sky://statusbar/update` with the item id and its new text.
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
