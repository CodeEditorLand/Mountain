//! # GenericRequest::FileSystem::WriteFile: write a file by path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: writes the
//!   `content` bytes to `path` (object), a bare string, or the first
//!   positional URI, creating or truncating the file, and replies `null`.
//! - Refuses a write failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.writeFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path`).
//! - `content` may be the object `content` field, the second positional
//!   argument, a byte array, a VSBuffer wrapper, a numeric-keyed object or a
//!   base64 string; anything else becomes an empty byte vector.
//! - Does not create missing parent directories.

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

/// Write the request's `content` bytes to its path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Path =
		crate::IPC::URIComponents::FromFilePath::ToPath(&super::super::Parameters::Path(&Params));

	let Content:Vec<u8> =
		super::super::Parameters::Bytes(&Params, "content", 1);

	match tokio::fs::write(&Path, &Content).await {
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
