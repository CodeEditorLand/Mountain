//! # Mountain::RPC::CocoonService::GenericNotification::Commands::UnregisterCommand: unregister
//!
//! ## Contract
//!
//! - `Fn(Params, Environment)`: reads `extensionId` and `commandId` from
//!   `Params` (defaulting to the empty string) and calls
//!   `Environment.UnregisterCommand`.
//! - `MUST` default a missing or non-string `extensionId` / `commandId` to the
//!   empty string (mechanism: `Texted` + `Or("")`).
//!
//! ## Limits
//!
//! - Does not report unregister failures: the awaited result is discarded (`let
//!   _ =`).
use serde_json::Value;
use Common::Command::{Executor, Executor::Trait as _};

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Unregisters a command from notification parameters, discarding the result.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let ExtensionID =
		M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

	let CommandID = M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic);

	let _ = Environment.UnregisterCommand(ExtensionID, CommandID).await;
}
