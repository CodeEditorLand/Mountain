//! # GenericRequest::FileSystem::CreateDir: make a directory tree
//!
//! ## What this is
//!
//! Creates the directory named by the request, building any missing parents.
//!
//! ## What it refuses
//!
//! - A partial tree: `create_dir_all` builds the whole chain or fails, so a
//!   half-created path is never reported as success.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	match tokio::fs::create_dir_all(Path).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(
				RequestID,
				-32000,
				format!("fs.createDir: {}", Error),
			)
		},
	}
}
