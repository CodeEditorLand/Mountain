//! # GenericRequest::Secrets::DeletePassword: remove a MainThread password
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   deletes the password stored under `extensionId` and `key` (object) or the
//!   first two positional arguments (MainThread `$deletePassword(extensionId,
//!   key)`) and replies `null`.
//! - Refuses a delete failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - Missing fields default to `""`.
//! - Replies `null` rather than `{ "success": true }`, matching the
//!   MainThread void contract.

use serde_json::Value;

use tonic::Response;

use Common::{Secret, Secret::Provider::Trait as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Delete the password and reply `null`.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let ExtensionID =
		super::super::Parameters::Text(&Params, "extensionId", 0);

	let Key = super::super::Parameters::Text(&Params, "key", 1);

	match Environment.DeleteSecret(ExtensionID, Key).await {
		Ok(()) => {
			super::super::FileSystem::Ok::Fn(RequestID, &Value::Null)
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
