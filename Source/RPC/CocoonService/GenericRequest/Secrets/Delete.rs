//! # GenericRequest::Secrets::Delete: remove a secret
//!
//! ## What this is
//!
//! Deletes the secret stored under an extension id and key.
//!
//! ## What it refuses
//!
//! - A deletion reported as done when it was not: the result is checked, so a
//!   failed delete is an error rather than a silent success.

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
	let ExtensionID = Params
		.get("extensionId")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Key =
		Params.get("key").and_then(|V| V.as_str()).unwrap_or("").to_string();

	match Environment.DeleteSecret(ExtensionID, Key).await {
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
