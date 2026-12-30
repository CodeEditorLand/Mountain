//! # GenericRequest::Secrets::Get: read one stored secret
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   returns `{ "value": <Stored> }` when a secret exists under `extensionId`
//!   and `key` (object) or the first two positional arguments (MainThread
//!   `$getPassword` shape), and `null` when none is stored.
//! - Refuses a lookup failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing `extensionId` or `key` defaults to `""` (mechanism:
//!   `Parameters::Text::Fn`).
//! - A stored empty string returns `{ "value": "" }`, distinct from `null`.
//! - Delegates lookup and persistence to `Environment.GetSecret`; this handler
//!   only maps its result.

/// Read the secret under `extensionId` and `key`.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ExtensionIdentifier =
		super::super::Parameters::Text::Fn(&Params, "extensionId", 0);

	let Key = super::super::Parameters::Text::Fn(&Params, "key", 1);

	match Environment
		.GetSecret(
			crate::IPC::WindServiceHandlers::Editor::Secrets::Namespace::Const
				.to_string(),
			crate::IPC::WindServiceHandlers::Editor::Secrets::Key::Extension(
				&ExtensionIdentifier,
				&Key,
			),
		)
		.await
	{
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

use serde_json::{Value, json};
use tonic::Response;
use Common::{Secret, Secret::Provider::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
