//! # GenericRequest::FileSystem::Delete: remove a file or a tree
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: removes `path`
//!   with `remove_dir_all` when it is a directory, otherwise `remove_file`.
//! - Refuses a failed removal: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"fs.delete: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Checks `is_dir` before deleting; a path that changes type in between is
//!   handled by the chosen call and may fail.
//! - A missing `path` defaults to `""` (mechanism: `Path_Value`).
//! - Does not distinguish a missing path from another I/O error.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

/// Delete a file, or a directory tree, at the request's path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = M!(Path_Value(Params));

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
