//! # Mountain::RPC::CocoonService::GenericNotification::SkyEmit::DisposeStatusBarItem: retire item
//!
//! ## Contract
//!
//! - `Fn(Params, Environment)`: reads `itemId` from `Params` (defaulting to the
//!   empty string) and emits `sky://statusbar/dispose` to window `main` with `{
//!   "id": <ItemID> }`.
//! - `MUST` emit the event even when `itemId` is missing, defaulting `id` to
//!   the empty string (mechanism: `Texted` + `Or("")`).
//!
//! ## Limits
//!
//! - Does not report emit failures: `let _ =` discards the emission result.
//! - Does not target any window other than `main`.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Emits `sky://statusbar/dispose` with the item id to the main window.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ItemID = M!(Params |> Key("itemId") |> Texted |> Or("") |> Genic);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://statusbar/dispose",
		json!({ "id": ItemID }),
	);
}
