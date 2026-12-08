use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	match Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.lock()
		.get_mut(&Channel)
	{
		Some(Entry) => {
			Entry.Clear();
		},

		None => {},
	}

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/clear",
		json!({ "channel": Channel }),
	);
}
