//! # GenericRequest::Secrets::Store: save a secret
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   stores `value` under `extensionId` and `key` and replies `{ "success":
//!   true }`.
//! - Refuses a failed store: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing `extensionId`, `key` or `value` defaults to `""` (mechanism:
//!   `Or`).
//! - Delegates persistence to `Environment.StoreSecret`; this handler only maps
//!   its result.

use serde_json::{Value, json};

use tonic::Response;

use Common::{Secret, Secret::Provider::Trait as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Store `value` under `extensionId` and `key`.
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
