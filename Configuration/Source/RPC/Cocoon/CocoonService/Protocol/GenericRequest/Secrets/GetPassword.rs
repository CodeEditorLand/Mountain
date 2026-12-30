//! # GenericRequest::Secrets::GetPassword: read a MainThread password
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   returns the stored string for `extensionId` and `key` (object) or the
//!   first two positional arguments (MainThread `$getPassword(extensionId,
//!   key)`), or `null` when absent.
//! - Refuses a lookup failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Unlike `Secrets::Get`, the reply is the raw string, matching the
//!   MainThread `$getPassword` contract.
//! - Missing fields default to `""`.

/// Read the password and return its raw value or `null`.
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
		Ok(Some(Stored)) => {
			super::super::FileSystem::Ok::Fn(RequestID, &Stored)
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

use serde_json::Value;
use tonic::Response;
use Common::{Secret, Secret::Provider::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
