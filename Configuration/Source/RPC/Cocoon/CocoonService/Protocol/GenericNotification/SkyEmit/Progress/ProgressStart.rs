//! # SkyEmit::Progress::ProgressStart: open a progress report
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://progress/start` to `main` with
//!   `{ cancellable, id, location, title }`.
//! - `MUST` default a missing `id` to `""` and `cancellable` to `false`
//!   (mechanism: `Or`).
//! - A missing `title` or `location` is sent as `null` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Does not validate the report id or retain report state.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Open a progress report by emitting `sky://progress/start`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	let Title = M!(Params |> Key("title") |> Texted |> Map(|S| S.to_string()));

	let Location = M!(Params |> Key("location") |> Clone);

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://progress/start",

		json!({ "cancellable": M!(Params |> Key("cancellable") |> Flagged |> Or(false)), "id": ID, "location": Location, "title": Title }),
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://progress/start",

			Error
		);
	}
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
