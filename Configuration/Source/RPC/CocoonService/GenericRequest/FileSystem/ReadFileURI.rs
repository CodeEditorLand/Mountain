//! # GenericRequest::FileSystem::ReadFileURI: read a file by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: reads `uri`
//!   (or a bare string) after removing every `file://` substring and returns
//!   its bytes as a JSON number array.
//! - `MUST` strip `file://` before touching the filesystem (mechanism:
//!   `Uri_Value`).
//! - Refuses a read failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"readFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Uri_Value`).
//! - `replace` removes every occurrence, not only a leading scheme.
//! - Applies no encoding; bytes go through `Ok::Fn` as serialised numbers.

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

/// Read a file by URI and return its bytes.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let URI = M!(Uri_Value(Params));

	match tokio::fs::read(&URI).await {
		Ok(Content) => super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("readFile: {}", Error))
		},
	}
}
