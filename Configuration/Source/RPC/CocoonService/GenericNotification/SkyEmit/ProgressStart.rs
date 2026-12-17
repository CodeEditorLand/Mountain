//! # SkyEmit::ProgressStart: open a progress report
//!
//! ## What this is
//!
//! Emits `sky://progress/start` with the report id, title and whether it can be
//! cancelled, so the renderer shows the progress entry.
//!
//! ## What it refuses
//!
//! - A dropped start: the fields default rather than the call being abandoned,
//!   so the renderer always learns that a report began.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	let Title =
		M!(Params |> Key("title") |> Texted |> Map(|S| S.to_string()));

	let Location = M!(Params |> Key("location") |> Clone);

	let Cancellable = M!(Params |> Key("cancellable") |> Flagged |> Or(false));

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://progress/start",

		json!({ "id": ID, "title": Title, "location": Location, "cancellable": Cancellable }),
	);
}
