//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Commands::RegisterCommand: register
//!
//! ## Contract
//!
//! - `Fn(Params, Environment)`: reads `commandId` and `extensionId` from
//!   `Params` and registers the command via `Environment.RegisterCommand`.
//!   A missing or empty `extensionId` resolves to `"cocoon-main"` so the
//!   command is proxied to the connected extension host.
//! - `MUST` default a missing or non-string `commandId` to the empty string and
//!   a missing or empty `extensionId` to `"cocoon-main"` (mechanism: `Texted` +
//!   `Or("")` + `SideCarOf`).
//!
//! ## Limits
//!
//! - Does not report registration failures: errors are logged at warn and the
//!   function returns `()`.

/// Registers a command from notification parameters, logging any failure.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	let SideCar = super::SideCarOf::Fn(&Params);

	match Environment
		.RegisterCommand(SideCar, CommandID.clone())
		.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] notification: registerCommand '{}' \
				 failed: {:?}",
				CommandID,
				Error
			)
		},
	}
}

use serde_json::Value;
use Common::Command::{Executor, Executor::Trait as _};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
