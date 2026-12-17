//! # GenericRequest::Commands::UnregisterCommand: drop a command
//!
//! ## What this is
//!
//! Removes the command registered by an extension, by extension id and command
//! id.
//!
//! ## What it refuses
//!
//! - An unregistered command still reachable: the result is checked, so a
//!   failed unregistration is an error rather than a success that leaves the
//!   command callable.

use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::Command::{Executor, Executor::Trait as _};
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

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
