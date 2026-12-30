//! # GenericRequest::Secrets::Delete: remove a secret
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   deletes the secret stored under `extensionId` and `key` (object) or the
//!   first two positional arguments (MainThread `$deletePassword` shape) and
//!   replies `{ "success": true }`.
//! - Refuses a failed delete: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing `extensionId` or `key` defaults to `""` (mechanism:
//!   `Parameters::Text::Fn`).
//! - Delegates lookup and persistence to `Environment.DeleteSecret`; this
//!   handler only maps its result.

/// Delete the secret under `extensionId` and `key`.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ExtensionIdentifier =
		super::super::Parameters::Text::Fn(&Params, "extensionId", 0);

	let Key = super::super::Parameters::Text::Fn(&Params, "key", 1);

	match Environment
		.DeleteSecret(
			crate::IPC::WindServiceHandlers::Editor::Secrets::Namespace::Const
				.to_string(),
			crate::IPC::WindServiceHandlers::Editor::Secrets::Key::Extension(
				&ExtensionIdentifier,
				&Key,
			),
		)
		.await
	{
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

use serde_json::{Value, json};
use tonic::Response;
use Common::{Secret, Secret::Provider::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
