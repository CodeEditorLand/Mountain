//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::ProgressEnd: close a progress report
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://notification/progress-end` to
//!   `main` with `{ id }`, reading the id from `id` or `handle` (default `""`).
//! - `MUST` accept both the `progress.start`/`progress.report` `handle` shape
//!   and the `progress.complete` `id` shape (mechanism: `Or_Else`).
//!
//! ## Limits
//!
//! - Does not track or validate the report id.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Close a progress report through `sky://notification/progress-end`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://notification/progress-end",

		json!({ "id": M!(Params
		|> Key("id")

		|> Texted
		|> Or_Else(|| M!(Params |> Key("handle") |> Texted))

		|> Or("")

		|> Genic) }),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://notification/progress-end",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
