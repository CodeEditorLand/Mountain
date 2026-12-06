use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ViewType = Params
		.get("viewType")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Title =
		Params.get("title").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Handle = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	let _ = Environment.ApplicationHandle.emit(
		"sky://webview/create",

		json!({
			"handle": Handle,
			"viewType": ViewType,
			"title": Title,
			"viewColumn": Params.get("viewColumn"),
			"preserveFocus": Params.get("preserveFocus").and_then(|V| V.as_bool()).unwrap_or(false),
		}),
	);

	super::super::FileSystem::OkResponse(
		RequestID,
		&json!({ "handle": Handle }),
	)
}
