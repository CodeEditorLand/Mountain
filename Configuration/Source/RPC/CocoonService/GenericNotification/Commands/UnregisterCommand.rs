//! # Mountain::RPC::CocoonService::GenericNotification::Commands::UnregisterCommand
//!
//! ## What this is
//!
//! Notification `unregisterCommand`: reads `extensionId` and `commandId` from
//! params (defaulting empty) and unregisters the command from the environment.
//!
//! ## What it refuses
//!
//! - Nothing locally: the unregister result is discarded.
use serde_json::Value;
use CommonLibrary::Command::{Executor, Executor::Trait as _};

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ExtensionID =
		M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	let _ = Environment.UnregisterCommand(ExtensionID, CommandID).await;
}
