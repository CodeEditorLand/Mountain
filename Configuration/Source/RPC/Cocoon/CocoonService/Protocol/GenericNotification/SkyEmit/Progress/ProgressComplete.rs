//! # SkyEmit::Progress::ProgressComplete: close a progress report
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://progress/complete` to `main`
//!   with `{ id }`.
//! - A missing `id` defaults to `""` and the event still fires (mechanism:
//!   `Or`).
//!
//! ## Limits
//!
//! - Does not track or validate the report id.
//! - Ignores the result of `emit_to`.

/// Close a progress report by emitting `sky://progress/complete`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://progress/complete",

		json!({ "id": M!(Params |> Key("id") |> Texted |> Or("") |> Genic) }),
	);
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
