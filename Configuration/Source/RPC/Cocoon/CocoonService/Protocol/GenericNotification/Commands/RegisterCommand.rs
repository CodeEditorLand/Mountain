//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Commands::RegisterCommand: register
//!
//! ## Contract
//!
//! - `Fn(Params, Environment)`: reads `commandId` and `extensionId` from
//!   `Params` (defaulting to the empty string) and registers the command via
//!   `Environment.RegisterCommand`.
//! - `MUST` default a missing or non-string `commandId` / `extensionId` to the
//!   empty string (mechanism: `Texted` + `Or("")`).
//!
//! ## Limits
//!
//! - Does not report registration failures: errors are logged at warn and the
//!   function returns `()`.

/// Registers a command from notification parameters, logging any failure.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	match Environment
		.RegisterCommand(
			M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic),

			CommandID.clone(),
		)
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
