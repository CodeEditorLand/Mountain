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
	let ItemID =
		Params.get("itemId").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Text =
		Params.get("text").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://statusbar/update", json!({ "id": ItemID, "text": Text }));

	super::super::FileSystem::OkResponse(RequestID, &json!({ "success": true }))
}
