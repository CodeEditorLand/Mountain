//! # GenericRequest::Commands::Execute: run a registered command
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   runs the command named by `id` with `arg` (default `null`) and returns its
//!   value through `FileSystem::Ok::Fn`.
//! - `MUST` pass the command's return value through unchanged (mechanism:
//!   `Ok::Fn(RequestID, &V)`).
//! - Refuses a command failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not check that `id` is non-empty; the provider resolves it.
//! - Only one argument is passed; a missing `arg` is `null`.

use serde_json::Value;
use tonic::Response;
use Common::Command::{Executor, Executor::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Execute a registered command by `id` and return its value or an error frame.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let CommandID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

	let Argument = M!(Params |> Key("arg") |> Clone |> Null);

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
