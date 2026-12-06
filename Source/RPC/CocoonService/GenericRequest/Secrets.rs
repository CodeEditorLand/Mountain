//! Generic-request secret-storage handlers for `process_mountain_request`.
//! Handles `getSecret`, `storeSecret`, `deleteSecret` using Cocoon's
//! `MountainGRPCClient` name conventions.
use CommonLibrary::Secret;
use CommonLibrary::Secret::Provider::Trait as _;
use serde_json::{Value, json};
use tonic::Response;
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use super::FileSystem::{ErrResponse, OkResponse};

pub async fn HandleGetSecret(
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

	match Environment.GetSecret(ExtensionID, Key).await {
		Ok(Some(V)) => OkResponse(RequestID, &json!({ "value": V })),

		Ok(None) => OkResponse(RequestID, &Value::Null),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub async fn HandleStoreSecret(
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
		Ok(()) => OkResponse(RequestID, &json!({ "success": true })),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub async fn HandleDeleteSecret(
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

	match Environment.DeleteSecret(ExtensionID, Key).await {
		Ok(()) => OkResponse(RequestID, &json!({ "success": true })),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}
