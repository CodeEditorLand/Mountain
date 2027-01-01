//! # GenericRequest::Commands::GetCommands: list registered commands
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Environment>) -> Response<GenericResponse>`: returns the
//!   identifiers of every command in the registry as a JSON string array.
//! - Refuses a registry failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Returns identifiers only; command metadata is not exposed.
//! - Takes no parameters; a caller-supplied parameter value is ignored.

/// Return all registered command identifiers.
pub async fn Fn(
	RequestID:u64,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	match Environment.GetAllCommands().await {
		Ok(Commands) => super::super::FileSystem::Ok::Fn(RequestID, &Commands),

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				Error.to_string(),
			)
		},
	}
}

use tonic::Response;

use Common::Command::{Executor, Executor::CommandExecutor as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
