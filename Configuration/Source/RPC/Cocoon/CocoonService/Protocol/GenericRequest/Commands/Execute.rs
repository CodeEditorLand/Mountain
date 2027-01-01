//! # GenericRequest::Commands::Execute: run a registered command
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   runs the command named by `id` with the whole `arg` / `args` / `arguments`
//!   value (default `null`) and returns its value through `FileSystem::Ok::Fn`.
//! - `MUST` pass the command's return value through unchanged (mechanism:
//!   `Ok::Fn(RequestID, &V)`).
//! - Refuses a command failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not check that `id` is non-empty; the provider resolves it.
//! - The argument value is forwarded unchanged; a missing argument is `null`.
//!   An array is passed as-is, so multi-argument callers keep every argument.

/// Execute a registered command by `id` and return its value or an error frame.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	// Accept the legacy `arg` field plus the `args` / `arguments` aliases used
	// by the object-shaped command callers. Forward the whole value so an
	// array argument list is not reduced to its first element.
	let Argument = ["arg", "args", "arguments"]
		.iter()
		.find_map(|Key| Params.get(*Key).filter(|Each| !Each.is_null()))
		.cloned()
		.unwrap_or(Value::Null);

	match Environment
		.ExecuteCommand(
			M!(Params |> Key("id") |> Texted |> Or("") |> Genic),

			Argument,
		)
		.await
	{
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

use serde_json::Value;

use tonic::Response;

use Common::Command::{Executor, Executor::CommandExecutor as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
