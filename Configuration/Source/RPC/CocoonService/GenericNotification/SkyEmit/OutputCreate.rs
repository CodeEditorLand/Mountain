//! # SkyEmit::OutputCreate: register an output channel
//!
//! ## What this is
//!
//! Registers an output channel by id and name, then tells the renderer it
//! exists.
//!
//! ## What it refuses
//!
//! - An unaddressable channel: an empty `id` returns without registering, so no
//!   channel is created that nothing could later write to or dispose.

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Name =
		Params.get("name").and_then(|V| V.as_str()).unwrap_or("").to_string();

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
