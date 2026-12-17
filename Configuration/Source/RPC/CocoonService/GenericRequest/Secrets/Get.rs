//! # GenericRequest::Secrets::Get: read one stored secret
//!
//! ## What this is
//!
//! Looks up the secret stored under an extension id and key, and returns it.
//!
//! ## What it refuses
//!
//! - A missing secret read as an empty one: the lookup distinguishes "stored"
//!   from "nothing stored", so an extension can tell an absent secret from one
//!   saved as the empty string.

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

	match Environment.GetSecret(ExtensionID, Key).await {
		Ok(Some(V)) => {
			super::super::FileSystem::Ok::Fn(RequestID, &json!({ "value": V }))
		},

		Ok(None) => super::super::FileSystem::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
