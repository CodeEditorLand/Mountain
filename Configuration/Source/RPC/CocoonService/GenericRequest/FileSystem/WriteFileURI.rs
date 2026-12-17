//! # GenericRequest::FileSystem::WriteFileURI: write a file by URI
//!
//! ## What this is
//!
//! Writes the byte array in `content` to the file named by `uri`, with the `file://` scheme stripped first.
//!
//! ## What it refuses
//!
//! - A URI handed to the filesystem: the scheme is removed before the path is used, so `file:///x` cannot become a relative path named `file:`.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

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
