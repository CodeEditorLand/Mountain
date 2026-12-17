//! # GenericRequest::Secrets::Store: save a secret
//!
//! ## What this is
//!
//! Stores a value under an extension id and key through the environment.
//!
//! ## What it refuses
//!
//! - A secret reported as saved when it was not: the store result is checked,
//!   so a failure comes back as JSON-RPC error -32000 rather than as success.

use serde_json::{Value, json};
use tonic::Response;
use CommonLibrary::{Secret, Secret::Provider::Trait as _};
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ExtensionID =
		M!(Params |> Key("extensionId") |> Texted |> Or("") |> Genic);

	let Key = M!(Params |> Key("key") |> Texted |> Or("") |> Genic);

	let V = M!(Params |> Key("value") |> Texted |> Or("") |> Genic);

	match Environment.StoreSecret(ExtensionID, Key, V).await {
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
