use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let URLString =
		Params.get("url").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": URLString }));
}
