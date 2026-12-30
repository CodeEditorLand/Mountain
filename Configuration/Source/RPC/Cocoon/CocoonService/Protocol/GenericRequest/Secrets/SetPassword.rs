//! # GenericRequest::Secrets::SetPassword: store a MainThread password
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   stores `value` under `extensionId` and `key` (object) or the first three
//!   positional arguments (MainThread `$setPassword(extensionId, key, value)`)
//!   and replies `null`.
//! - Refuses a store failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing fields default to `""`.
//! - Replies `null` rather than `{ "success": true }`, matching the MainThread
//!   void contract.

/// Store the password and reply `null`.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ExtensionIdentifier =
		super::super::Parameters::Text::Fn(&Params, "extensionId", 0);

	let Key = super::super::Parameters::Text::Fn(&Params, "key", 1);

	let SecretValue = super::super::Parameters::Text::Fn(&Params, "value", 2);

	match Environment
		.StoreSecret(
			crate::IPC::WindServiceHandlers::Editor::Secrets::Namespace::Const
				.to_string(),
			crate::IPC::WindServiceHandlers::Editor::Secrets::Key::Extension(
				&ExtensionIdentifier,
				&Key,
			),
			SecretValue,
		)
		.await
	{
		Ok(()) => super::super::FileSystem::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}

use serde_json::Value;
use tonic::Response;
use Common::{Secret, Secret::Provider::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
