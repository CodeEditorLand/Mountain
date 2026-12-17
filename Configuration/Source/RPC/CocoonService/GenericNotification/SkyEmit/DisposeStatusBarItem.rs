//! # SkyEmit::DisposeStatusBarItem: retire one status-bar item
//!
//! ## What this is
//!
//! Emits `sky://statusbar/dispose` carrying the item id, so the renderer
//! removes exactly the item the extension asked to retire.
//!
//! ## What it refuses
//!
//! - A dropped call: a missing `itemId` defaults to an empty string and the
//!   event still fires, so the renderer learns the disposal happened instead of
//!   seeing nothing.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ItemID = M!(Params |> Key("itemId") |> Texted |> Or("") |> Genic);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://statusbar/dispose",
		json!({ "id": ItemID }),
	);
}
