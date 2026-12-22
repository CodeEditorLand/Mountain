//! # SkyEmit::OutputCreate: register an output channel
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: inserts an `OutputChannelStateDTO` for a
//!   non-empty `id`, sets its `Name` only when the stored name is empty, then
//!   emits `sky://output/create` to `main` with `{ id, name }`.
//! - `MUST NOT` overwrite an existing non-empty channel name (mechanism: `if
//!   Entry.Name.is_empty()`).
//! - A missing `id` or `name` defaults to `""` (mechanism: `Or`).
//!
//! ## Limits
//!
//! - An empty `id` skips registration but the event is still emitted.
//! - Does not validate name length; `OutputChannelStateDTO::Create` is not used
//!   here.
//! - Ignores the result of `emit_to`.

use serde_json::{Value, json};

use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Register an output channel and tell the renderer it exists.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	let Name = M!(Params |> Key("name") |> Texted |> Or("") |> Genic);

	if !ID.is_empty() {
		let _ = Environment
			.ApplicationState
			.Feature
			.OutputChannels
			.OutputChannels
			.update_or_insert(
				ID.clone(),

				OutputChannelStateDTO::default(),

				|_, Entry, _| {
					if Entry.Name.is_empty() {
						Entry.Name = Name.clone();
					}
				},
			);
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://output/create",

		json!({ "id": ID, "name": Name }),
	);
}
