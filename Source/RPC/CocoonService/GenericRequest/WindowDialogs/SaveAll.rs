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

	match Environment.ApplicationHandle.emit(
		"sky://editor/saveAll",
		json!({ "includeUntitled": IncludeUntitled }),
	) {
		Ok(()) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({ "success": true }),
			)
		},

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("editor.saveAll: {}", Error),
			)
		},
	}
}
