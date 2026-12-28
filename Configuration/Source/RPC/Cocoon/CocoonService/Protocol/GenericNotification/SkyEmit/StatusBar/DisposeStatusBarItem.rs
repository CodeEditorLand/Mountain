//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::DisposeStatusBarItem: retire item
//!
//! ## Contract
//!
//! - `Fn(Params, Environment)`: reads `id` (falling back to `itemId`, then the
//!   empty string) and emits `sky://statusbar/dispose` to window `main` with `{
//!   "id": <ItemID> }`.
//! - `MUST` emit the event even when `id`/`itemId` is missing, defaulting `id`
//!   to the empty string (mechanism: `Texted` + `Or("")`).
//!
//! ## Limits
//!
//! - Does not report emit failures: `let _ =` discards the emission result.
//! - Does not target any window other than `main`.
//! - A failed `emit_to` is logged under `sky-emit` and is not reported to the
//!   caller.

/// Emits `sky://statusbar/dispose` with the item id to the main window.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://statusbar/dispose",

		json!({ "id": M!(Params |> Key("id") |> Texted |> Or_Else(|| M!(Params |> Key("itemId") |> Texted)) |> Or("") |> Genic) }),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://statusbar/dispose",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
