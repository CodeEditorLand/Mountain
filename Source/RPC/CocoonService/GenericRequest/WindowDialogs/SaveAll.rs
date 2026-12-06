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
	let IncludeUntitled = Params
		.get("includeUntitled")
		.and_then(|V| V.as_bool())
		.unwrap_or(false);

	let _ = Environment.ApplicationHandle.emit(
		"sky://editor/saveAll",
		json!({ "includeUntitled": IncludeUntitled }),
	);

	super::super::FileSystem::OkResponse(RequestID, &json!({ "success": true }))
}
