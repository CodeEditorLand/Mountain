//! # GenericRequest::FileSystem::Rename: move a path
//!
//! ## What this is
//!
//! Renames `from` to `to`.
//!
//! ## What it refuses
//!
//! - A silent move: a rename that the filesystem refuses - across devices, or
//!   onto an existing path - is returned as -32000 rather than treated as done.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let From = Params.get("from").and_then(|V| V.as_str()).unwrap_or("");

	let To = Params.get("to").and_then(|V| V.as_str()).unwrap_or("");

	match tokio::fs::rename(From, To).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.rename: {}", Error))
		},
	}
}
