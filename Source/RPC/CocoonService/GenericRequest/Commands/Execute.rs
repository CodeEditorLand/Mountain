//! # GenericRequest::Commands::Execute: run a registered command
//!
//! ## What this is
//!
//! Runs the command named by `commandId` with its first argument and returns
//! whatever the command returned.
//!
//! ## What it refuses
//!
//! - A fabricated result: the command's own return value is passed through
//!   unchanged, so the extension sees what the command produced rather than a
//!   generic acknowledgement.

use serde_json::Value;
use tonic::Response;
use CommonLibrary::Command::{Executor, Executor::Trait as _};
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let CommandID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Argument = Params.get("arg").cloned().unwrap_or(Value::Null);

	match Environment.ExecuteCommand(CommandID, Argument).await {
		Ok(V) => super::super::FileSystem::Ok::Fn(RequestID, &V),

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
