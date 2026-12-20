//! # GenericRequest::Commands::ExecuteCommand: run a command and return its value
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   runs the command named by `commandId` with the first element of
//!   `arguments` (default `null`) and returns `{"result": <value>}`.
//! - `MUST` wrap the command's return value as `{ "result": <value> }`
//!   (mechanism: `json!`).
//! - Refuses a command failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Only the first element of `arguments` is passed; the rest are ignored.
//! - A missing `commandId` defaults to `""` (mechanism: `Or`).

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
	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	match Environment
		.ExecuteCommand(
			CommandID,
			M!(
				Params
					|> Key("arguments")
					|> Listed
					|> Map(|A| A.first().cloned().unwrap_or(Value::Null))
					|> Or(Value::Null)
			),
		)
		.await
	{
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
