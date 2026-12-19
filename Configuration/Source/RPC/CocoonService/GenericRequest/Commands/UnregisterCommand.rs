//! # GenericRequest::Commands::UnregisterCommand: drop a command
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   unregisters `commandId` for `extensionId` and returns
//!   `{"success": true}` on success.
//! - Refuses a provider error: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not verify that the command existed:
//!   `Environment::UnregisterCommand` removes the id and reports success even
//!   when absent.
//! - The provider currently ignores `extensionId`.
//! - Missing ids default to `""` (mechanism: `Or`).

use serde_json::{Value, json};
use tonic::Response;
use Common::Command::{Executor, Executor::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Unregister an extension command and report success or an error frame.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ExtensionID =
		M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	match Environment.UnregisterCommand(ExtensionID, CommandID).await {
		Ok(()) => {
			super::super::FileSystem::Ok::Fn(
				RequestID,
				&json!({ "success": true }),
			)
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
