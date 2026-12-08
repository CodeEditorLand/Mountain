//! # GenericRequest::Commands::ExecuteCommand: run a command and return its value
//!
//! ## What this is
//!
//! Runs the command named by `commandId` with its first argument and returns `{
//! "result": <value> }`.
//!
//! ## What it refuses
//!
//! - A swallowed return value: the command's own result is wrapped and
//!   returned, so the extension receives what the command produced rather than
//!   a bare acknowledgement.

use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::Command::{Executor, Executor::Trait as _};
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(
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
		Ok(V) => {
			super::super::FileSystem::Ok::Fn(RequestID, &json!({ "result": V }))
		},

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
