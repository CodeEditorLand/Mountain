//! # GenericRequest::FileSystem::WriteFileURI: write a file by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: writes the
//!   `content` byte array to `uri` (or a bare string) after removing every
//!   `file://` substring, and replies `null`.
//! - `MUST` strip `file://` before touching the filesystem (mechanism:
//!   `Uri_Value`).
//! - Refuses a write failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"writeFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Uri_Value`).
//! - `replace` removes every occurrence, not only a leading scheme.
//! - A missing or non-array `content` becomes an empty byte vector (mechanism:
//!   `Bytes`).
//! - Does not create missing parent directories.

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

/// Write the request's `content` bytes to its URI.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let URI = M!(Uri_Value(Params));

	let Content:Vec<u8> = M!(Bytes(Params, "content"));

	match tokio::fs::write(&URI, &Content).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("writeFile: {}", Error))
		},
	}
}
