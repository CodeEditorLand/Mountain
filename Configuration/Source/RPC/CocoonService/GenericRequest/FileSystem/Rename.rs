//! # GenericRequest::FileSystem::Rename: move a path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: renames the
//!   `from` path to `to` and replies `null`.
//! - Refuses a rename the filesystem rejects: returns `FileSystem::Err::Fn`
//!   with code `-32000` and `"fs.rename: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `from` or `to` defaults to `""` (mechanism: `Key` + `Or`).
//! - Overwrite behaviour follows the platform's `rename`; an existing
//!   destination is not refused on every platform.
//! - Does not create missing parent directories.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

/// Rename the `from` path to `to`.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let From = M!(Params |> Key("from") |> Texted |> Or(""));

	let To = M!(Params |> Key("to") |> Texted |> Or(""));

	match tokio::fs::rename(From, To).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.rename: {}", Error))
		},
	}
}
