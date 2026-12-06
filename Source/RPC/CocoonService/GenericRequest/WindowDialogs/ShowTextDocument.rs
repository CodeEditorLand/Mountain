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
	let URI = Params
		.get("uri")
		.and_then(|V| V.get("value").or(Some(V)))
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let ViewColumn =
		Params.get("viewColumn").and_then(|V| V.as_i64()).map(|N| N + 2);

	let PreserveFocus =
		Params.get("preserveFocus").and_then(|V| V.as_bool()).unwrap_or(false);

	let _ = Environment.ApplicationHandle.emit(
		"sky://editor/openDocument",

		json!({ "uri": URI, "viewColumn": ViewColumn, "preserveFocus": PreserveFocus }),
	);

	super::super::FileSystem::OkResponse(RequestID, &json!({ "success": true }))
}
