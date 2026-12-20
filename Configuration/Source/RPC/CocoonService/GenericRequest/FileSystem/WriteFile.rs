//! # GenericRequest::FileSystem::WriteFile: write a file by path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: writes the
//!   `content` byte array to `path` (or a bare string), creating or truncating
//!   the file, and replies `null`.
//! - Refuses a write failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.writeFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Path_Value`).
//! - A missing or non-array `content` becomes an empty byte vector (mechanism:
//!   `Bytes`).
//! - Non-numeric elements of `content` are dropped and values are truncated to
//!   `u8` (mechanism: `Bytes`).
//! - Does not create missing parent directories.

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

/// Write the request's `content` bytes to its path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Path = M!(Path_Value(Params));

	let Content:Vec<u8> = M!(Bytes(Params, "content"));

	match tokio::fs::write(Path, &Content).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(
				RequestID,

				-32000,

				format!("fs.writeFile: {}", Error),
			)
		},
	}
}
