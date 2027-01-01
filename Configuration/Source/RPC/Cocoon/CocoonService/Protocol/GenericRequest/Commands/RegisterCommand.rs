//! # GenericRequest::Commands::RegisterCommand: register a command
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   registers the command named by `commandID` or `id` (object) or the first
//!   positional argument (MainThread `$registerCommand(id)`), using
//!   `extensionId` when present and `"cocoon-main"` otherwise, and replies `{
//!   "success": true }`.
//! - Mirrors each successful registration to Sky on `sky://command/register`
//!   through `Registration::EmitRegisteredCommand`.
//! - Refuses a registration failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `commandID`/`id` defaults to `""`.
//! - A positional second argument is treated as the sidecar identifier.
//! - A successful registration does not verify that the command was not already
//!   registered.

/// Register a sidecar command and report success or an error frame.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	// Cocoon's Relay normalizes `$registerCommand(id)` to `{ id }`, while the
	// legacy object shape carries `commandID`. Accept both (and the first
	// positional element for the MainThread array shape).
	let CommandID = {
		let Named = super::super::Parameters::Text::Fn(&Params, "commandID", 0);

		if Named.is_empty() {
			super::super::Parameters::Text::Fn(&Params, "id", 0)
		} else {
			Named
		}
	};

	let ExtensionID =
		super::super::Parameters::Text::Fn(&Params, "extensionId", 1);

	let SideCar = match ExtensionID.is_empty() {
		true => "cocoon-main".to_string(),

		false => ExtensionID,
	};

	match Environment.RegisterCommand(SideCar, CommandID.clone()).await {
		Ok(()) => {
			crate::Track::Effect::CreateEffectForRequest::Commands::Registration::EmitRegisteredCommand::Fn(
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
