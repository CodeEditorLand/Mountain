//! # GenericRequest::FileSystem::ReadFileURI: read a file by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: reads `uri`
//!   (object), a bare string, or the first positional URI after decoding a
//!   `file://` URI or `UriComponents` object to a native path and returns its
//!   bytes as a JSON number array.
//! - `MUST` decode `file://` before touching the filesystem (mechanism:
//!   `FromFilePath::FromRequest`), so percent escapes and the Windows
//!   `/C:/...` drive form become a real path.
//! - Refuses a read failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"readFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::Uri`).
//! - Applies no encoding; bytes go through `Ok::Fn` as serialised numbers.

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

/// Read a file by URI and return its bytes.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let URI = crate::IPC::URIComponents::FromFilePath::ToPath(
		&super::super::Parameters::Uri(&Params),
	);

	match tokio::fs::read(&URI).await {
		Ok(Content) => super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("readFile: {}", Error))
		},
	}
}
