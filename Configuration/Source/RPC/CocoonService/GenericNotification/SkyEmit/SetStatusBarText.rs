//! # SkyEmit::SetStatusBarText: update a status-bar item
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://statusbar/update` to `main`
//!   with `{ id, text }`.
//! - `MUST` default missing `itemId` or `text` to `""` (mechanism: `Or`).
//!
//! ## Limits
//!
//! - Does not validate the item id or retain status-bar state.
//! - Ignores the result of `emit_to`.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Update a status-bar item's text through `sky://statusbar/update`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ItemID = M!(Params |> Key("itemId") |> Texted |> Or("") |> Genic);

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://statusbar/update",
		json!({ "id": ItemID, "text": Text }),
	);
}
