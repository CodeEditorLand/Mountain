//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Commands::UnregisterCommand: unregister
//!
//! ## Contract
//!
//! - `Fn(Params, Environment)`: reads `extensionId` and `commandID` from
//!   `Params` (the sidecar defaults to `"cocoon-main"` when absent) and calls
//!   `Environment.UnregisterCommand`.
//! - Mirrors each successful unregistration to Sky on
//!   `sky://command/unregister` through
//!   `Registration::EmitUnregisteredCommand`.
//! - `MUST` default a missing or non-string `commandID` to the empty string and
//!   a missing or empty `extensionId` to `"cocoon-main"` (mechanism: `Texted` +
//!   `Or("")` + `SideCarOf`).
//!
//! ## Limits
//!
//! - Does not propagate unregister failures: errors are logged at warn and the
//!   function returns `()`.

/// Unregisters a command from notification parameters, logging any failure.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let SideCar = super::SideCarOf::Fn(&Params);

	let CommandID = M!(Params |> Key("commandID") |> Texted |> Or("") |> Genic);

	match Environment.UnregisterCommand(SideCar, CommandID.clone()).await {
		Ok(()) => {
			crate::Track::Effect::CreateEffectForRequest::Commands::Registration::EmitUnregisteredCommand::Fn(
				&Environment.ApplicationHandle,

				&CommandID,
			);
		},

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] notification: unregisterCommand '{}' \
				 failed: {:?}",
				CommandID,

				Error
			)
		},
	}
}

use serde_json::Value;

use Common::Command::{Executor, Executor::CommandExecutor as _};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
