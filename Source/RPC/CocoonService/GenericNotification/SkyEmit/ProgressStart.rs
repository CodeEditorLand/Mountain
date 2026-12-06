use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Title =
		Params.get("title").and_then(|V| V.as_str()).map(|S| S.to_string());

	let Location = Params.get("location").cloned();

	let Cancellable =
		Params.get("cancellable").and_then(|V| V.as_bool()).unwrap_or(false);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://progress/start",

		json!({ "id": ID, "title": Title, "location": Location, "cancellable": Cancellable }),
	);
}
