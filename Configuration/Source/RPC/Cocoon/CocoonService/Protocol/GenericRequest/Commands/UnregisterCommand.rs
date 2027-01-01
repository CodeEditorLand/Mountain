//! # GenericRequest::Commands::UnregisterCommand: drop a command
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   unregisters `commandID` or `id` (object) or the first positional argument
//!   (MainThread `$unregisterCommand(id)`), using `extensionId` when present
//!   and `"cocoon-main"` otherwise, and returns `{"success": true}` on success.
//! - Mirrors each successful unregistration to Sky on
//!   `sky://command/unregister` through
//!   `Registration::EmitUnregisteredCommand`.
//! - Refuses a provider error: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not verify that the command existed: `Environment::UnregisterCommand`
//!   removes the id and reports success even when absent.
//! - The provider currently ignores the sidecar identifier.
//! - Missing ids default to `""` (mechanism: `Parameters::Text::Fn`).

/// Unregister an extension command and report success or an error frame.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let ExtensionID =
		super::super::Parameters::Text::Fn(&Params, "extensionId", 1);

	let SideCar = match ExtensionID.is_empty() {
		true => "cocoon-main".to_string(),

		false => ExtensionID,
	};

	// Cocoon's Relay sends `{ commandID, id }`; accept either field so an
	// `id`-only object shape does not silently unregister the empty id.
	let CommandID = {
		let Named = super::super::Parameters::Text::Fn(&Params, "commandID", 0);

		if Named.is_empty() {
			super::super::Parameters::Text::Fn(&Params, "id", 0)
		} else {
			Named
		}
	};

	match Environment.UnregisterCommand(SideCar, CommandID.clone()).await {
		Ok(()) => {
			crate::Track::Effect::CreateEffectForRequest::Commands::Registration::EmitUnregisteredCommand::Fn(
				&Environment.ApplicationHandle,

				&CommandID,
			);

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

use serde_json::{Value, json};

use tonic::Response;

use Common::Command::{Executor, Executor::CommandExecutor as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
