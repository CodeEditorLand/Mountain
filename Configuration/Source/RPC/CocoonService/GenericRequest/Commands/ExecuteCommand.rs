//! # GenericRequest::Commands::ExecuteCommand: run a command and return its value
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   delegates `commandId`/`arguments` extraction to the
//!   `VSCodeAPI/commands/executeCommand` tile
//!   (`VSCodeAPI::commands::executeCommand::Resolve(&params_json)`), runs the
//!   named command with the first element of `arguments` (default `null`) and
//!   returns `{"result": <value>}`.
//! - `MUST` wrap the command's return value as `{ "result": <value> }`
//!   (mechanism: `json!`).
//! - Refuses a command failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Only the first element of `arguments` is passed; the rest are ignored.
//! - A missing `commandId` defaults to `""` (tile `Resolve` returns the empty
//!   string for an absent/non-string id).

use serde_json::{Value, json};

use tonic::Response;

use Common::Command::{Executor, Executor::Trait as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Execute a registered command by `commandId` and wrap its value in `result`.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Params_JSON =
		serde_json::to_string(&Params).unwrap_or_else(|_| "{}".to_string());

	let Instruction = crate::Tile::Dispatch(
		crate::VSCodeAPI::commands::executeCommand::SURFACE,

		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Parsed:Value =
		serde_json::from_str(&Instruction).unwrap_or(Value::Null);

	let Command_ID =
		Parsed.get("command").and_then(Value::as_str).unwrap_or("").to_string();

	let Args = Parsed
		.get("args")
		.cloned()
		.and_then(|Value| {
			Value.as_array().and_then(|Items| Items.first().cloned())
		})
		.unwrap_or(Value::Null);

	match Environment.ExecuteCommand(Command_ID, Args).await {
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
