//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Commands::UnregisterCommand: unregister
//!
//! ## Contract
//!
//! - `Fn(Params, Environment)`: reads `extensionId` and `commandId` from
//!   `Params` (the sidecar defaults to `"cocoon-main"` when absent) and calls
//!   `Environment.UnregisterCommand`.
//! - `MUST` default a missing or non-string `commandId` to the empty string and
//!   a missing or empty `extensionId` to `"cocoon-main"` (mechanism: `Texted` +
//!   `Or("")` + `SideCarOf`).
//!
//! ## Limits
//!
//! - Does not report unregister failures: the awaited result is discarded (`let
//!   _ =`).

/// Unregisters a command from notification parameters, discarding the result.
pub async fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let SideCar = super::SideCarOf::Fn(&Params);

	let _ = Environment
		.UnregisterCommand(
			SideCar,
			M!(Params |> Key("commandId") |> Texted |> Or("") |> Genic),
		)
		.await;
}

use serde_json::Value;
use Common::Command::{Executor, Executor::Trait as _};

use crate::Environment::MountainEnvironment::MountainEnvironment;
