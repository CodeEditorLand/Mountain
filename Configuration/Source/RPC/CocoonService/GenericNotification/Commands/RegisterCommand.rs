//! # Mountain::RPC::CocoonService::GenericNotification::Commands::RegisterCommand
//!
//! ## What this is
//!
//! Notification `registerCommand`: reads `commandId` and `extensionId` from
//! params (defaulting empty) and registers the command with the environment.
//!
//! ## What it refuses
//!
//! - Registration failures: logged as a warning rather than propagated.
use serde_json::Value;
use CommonLibrary::Command::{Executor, Executor::Trait as _};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	let ExtensionID =
		M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

	match Environment.RegisterCommand(ExtensionID, CommandID.clone()).await {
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
