//! Generic-request command handlers for `process_mountain_request`.
//! Handles `commands.execute`, `executeCommand`, and `unregisterCommand`
//! using Cocoon's `MountainGRPCClient` method name conventions.
use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::Command::Executor;
use CommonLibrary::Command::Executor::Trait as _;
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use super::FileSystem::{ErrResponse, OkResponse};

pub async fn HandleCommandsExecute(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let CommandID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Argument = Params.get("arg").cloned().unwrap_or(Value::Null);

	match Environment.ExecuteCommand(CommandID, Argument).await {
		Ok(V) => OkResponse(RequestID, &V),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub async fn HandleExecuteCommand(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let CommandID = Params
		.get("commandId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Argument = Params
		.get("arguments")
		.and_then(|A| A.as_array())
		.and_then(|A| A.first())
		.cloned()
		.unwrap_or(Value::Null);

	match Environment.ExecuteCommand(CommandID, Argument).await {
		Ok(V) => OkResponse(RequestID, &json!({ "result": V })),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub async fn HandleUnregisterCommand(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ExtensionID = Params
		.get("extensionId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let CommandID = Params
		.get("commandId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	match Environment.UnregisterCommand(ExtensionID, CommandID).await {
		Ok(()) => OkResponse(RequestID, &json!({ "success": true })),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}
