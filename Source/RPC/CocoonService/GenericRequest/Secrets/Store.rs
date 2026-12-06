use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::Secret;
use CommonLibrary::Secret::Provider::Trait as _;
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ExtensionID = Params
		.get("extensionId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Key =
		Params.get("key").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let V =
		Params.get("value").and_then(|V| V.as_str()).unwrap_or("").to_string();

	match Environment.StoreSecret(ExtensionID, Key, V).await {
		Ok(()) => {
			super::super::FileSystem::OkResponse(
				RequestID,
				&json!({ "success": true }),
			)
		},

		Err(Error) => {
			super::super::FileSystem::ErrResponse(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
