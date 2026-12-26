//! # SkyEmit::StatusBar::SetStatusBarText: update a status-bar item
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://statusbar/update` to `main`
//!   with `{ id, text }`; `id` reads `itemId` first, then `id`.
//! - `MUST` default missing `itemId` or `text` to `""` (mechanism: `Or`).
//!
//! ## Limits
//!
//! - Does not validate the item id or retain status-bar state.
//! - Ignores the result of `emit_to`.

/// Update a status-bar item's text through `sky://statusbar/update`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://statusbar/update",

		json!({ "id": M!(Params |> Key("itemId") |> Texted |> Or_Else(|| M!(Params |> Key("id") |> Texted)) |> Or("") |> Genic), "text": M!(Params |> Key("text") |> Texted |> Or("") |> Genic) }),
	);
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
