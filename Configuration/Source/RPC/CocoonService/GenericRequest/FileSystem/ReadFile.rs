//! # GenericRequest::FileSystem::ReadFile: read a file by path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: reads `path`
//!   (object), a bare string, or the first positional URI and returns its bytes
//!   as a JSON number array.
//! - Refuses a read failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.readFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path`).
//! - Applies no encoding; bytes go through `Ok::Fn` as serialised numbers.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

/// Read a file by path and return its bytes.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = crate::IPC::URIComponents::FromFilePath::ToPath(
		&super::super::Parameters::Path(&Params),
	);

	match tokio::fs::read(&Path).await {
		Ok(Content) => super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.readFile: {}", Error))
		},
	}
}
