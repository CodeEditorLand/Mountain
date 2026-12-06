use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Channel = Params
		.get("channel")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	Environment.ApplicationState.Feature.OutputChannels.Remove(&Channel);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://output/dispose",
		json!({ "channel": Channel }),
	);
}
