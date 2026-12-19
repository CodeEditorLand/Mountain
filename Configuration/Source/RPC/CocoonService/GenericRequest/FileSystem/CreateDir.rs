//! # GenericRequest::FileSystem::CreateDir: make a directory tree
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: creates the
//!   directory named by `path` (or a bare string) with any missing parents
//!   (mechanism: `tokio::fs::create_dir_all`).
//! - Refuses a failed creation: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"fs.createDir: <Error>"` (mechanism: `match`).
//! - Refuses a partial tree: `create_dir_all` builds the whole chain or fails
//!   (mechanism: `Result` from `create_dir_all`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Path_Value`).
//! - Does not report which parent failed.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

/// Create a directory tree at the request's path.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = M!(Path_Value(Params));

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
