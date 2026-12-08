//! # GenericRequest::FileSystem::ReadFileURI: read a file by URI
//!
//! ## What this is
//!
//! Reads the file named by `uri`, with the `file://` scheme stripped first.
//!
//! ## What it refuses
//!
//! - A URI handed to the filesystem: the scheme is removed before the path is used, so `file:///x` does not become a relative path named `file:`.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.as_str())
		.or_else(|| Params.as_str())
		.unwrap_or("")
		.replace("file://", "");

	match tokio::fs::read(&URI).await {
		Ok(Content) => super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("readFile: {}", Error))
		},
	}
}
