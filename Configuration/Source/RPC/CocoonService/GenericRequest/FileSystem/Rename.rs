//! # GenericRequest::FileSystem::Rename: move a path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: renames the
//!   `from` path to `to` (object) or the first positional URI to the second
//!   positional URI and replies `null`.
//! - Refuses a rename the filesystem rejects: returns `FileSystem::Err::Fn`
//!   with code `-32000` and `"fs.rename: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `from` or `to` defaults to `""` (mechanism:
//!   `Parameters::Uri_Field`).
//! - Overwrite behaviour follows the platform's `rename`; an existing
//!   destination is not refused on every platform.
//! - Does not create missing parent directories.

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

/// Rename the `from` path to `to`.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let From = crate::IPC::URIComponents::FromFilePath::ToPath(
		&super::super::Parameters::Uri_Field(&Params, "from", 0),
	);

	let To = crate::IPC::URIComponents::FromFilePath::ToPath(
		&super::super::Parameters::Uri_Field(&Params, "to", 1),
	);

	match tokio::fs::rename(&From, &To).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.rename: {}", Error))
		},
	}
}
