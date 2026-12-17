//! # SkyEmit::SetStatusBarText: update a status-bar item
//!
//! ## What this is
//!
//! Emits `sky://statusbar/update` with the item id and its new text, so the
//! renderer shows the change the extension made.
//!
//! ## What it refuses
//!
//! - A dropped update: a missing `itemId` or `text` defaults to an empty string
//!   and the event still fires, so the renderer sees the state the extension
//!   intended rather than a stale one.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ItemID = M!(Params |> Key("itemId") |> Texted |> Or("") |> Genic);

	let Text = M!(Params |> Key("text") |> Texted |> Or("") |> Genic);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://statusbar/update",
		json!({ "id": ItemID, "text": Text }),
	);
}
