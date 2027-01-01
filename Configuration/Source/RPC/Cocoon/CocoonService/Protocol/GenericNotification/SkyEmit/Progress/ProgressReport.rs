//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::ProgressReport: advance a progress report
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://notification/progress-update`
//!   to `main` with `{ id, increment, message }`, reading the id from `id` or
//!   `handle` (default `""`), `message` from `message` (default `""`) and
//!   `increment` from `increment` (default `0.0`).
//! - `MUST` accept both the `progress.start`/`progress.report` `handle` shape
//!   and the `progress.update` `id` shape (mechanism: `Or_Else`).
//!
//! ## Limits
//!
//! - Does not coalesce updates; the Vine-side `ProgressReport` atom owns the
//!   batch window, so each legacy call emits immediately.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Advance a progress report through `sky://notification/progress-update`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://notification/progress-update",

		json!({
			"id": M!(Params
		|> Key("id")
		|> Texted
		|> Or_Else(|| M!(Params |> Key("handle") |> Texted))
		|> Or("")
		|> Genic),
			"increment": M!(Option_Float(Params, "increment")),
			"message": M!(Params |> Key("message") |> Texted |> Or("") |> Genic),
		}),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://notification/progress-update",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
