//! # GenericRequest::FileSystem::ReadFile: read a file by path
//!
//! ## What this is
//!
//! Reads the file named by `path` (or by a bare string) and returns its bytes.
//!
//! ## What it refuses
//!
//! - An empty file standing in for a missing one: a read error is returned as
//!   JSON-RPC error -32000, never as empty content that the extension would
//!   treat as an empty file.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	match tokio::fs::read(Path).await {
		Ok(Content) => super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.readFile: {}", Error))
		},
	}
}
