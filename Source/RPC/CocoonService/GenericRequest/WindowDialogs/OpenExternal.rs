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
	let Url = Params
		.as_str()
		.or_else(|| Params.get("url").and_then(|V| V.as_str()))
		.unwrap_or("")
		.to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": Url }));

	super::super::FileSystem::OkResponse(RequestID, &json!({ "success": true }))
}
