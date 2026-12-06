use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Name =
		Params.get("name").and_then(|V| V.as_str()).unwrap_or("").to_string();

	if !ID.is_empty() {
		let mut Channels = Environment
			.ApplicationState
			.Feature
			.OutputChannels
			.OutputChannels
			.lock();

		let Entry = Channels.entry(ID.clone()).or_default();

		if Entry.Name.is_empty() {
			Entry.Name = Name.clone();
		}
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/create",
		json!({ "id": ID, "name": Name }),
	);
}
