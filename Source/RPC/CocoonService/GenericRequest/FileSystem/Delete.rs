//! # GenericRequest::FileSystem::Delete: remove a file or a tree
//!
//! ## What this is
//!
//! Deletes the named path - a directory with everything under it, or a single
//! file.
//!
//! ## What it refuses
//!
//! - A half-deleted directory: a directory goes through `remove_dir_all`, so a
//!   non-empty tree is removed entirely rather than failing at the first
//!   non-empty directory.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	let Result = match std::path::Path::new(Path).is_dir() {
		true => tokio::fs::remove_dir_all(Path).await,

		false => tokio::fs::remove_file(Path).await,
	};

	match Result {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.delete: {}", Error))
		},
	}
}
