//! # SkyEmit::Progress::ProgressUpdate: advance a progress report
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://progress/update` to `main`
//!   with `{ id, increment, message }`.
//! - `MUST` default a missing `id` to `""` and send missing `increment` or
//!   `message` as `null` (mechanism: `Or`/`Option`).
//!
//! ## Limits
//!
//! - Does not validate or retain report state; `increment` is not clamped.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Advance a progress report by emitting `sky://progress/update`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	let Message =
		M!(Params |> Key("message") |> Texted |> Map(|S| S.to_string()));

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://progress/update",

		json!({ "id": ID, "increment": M!(Option_Float(Params, "increment")), "message": Message }),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://progress/update",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
