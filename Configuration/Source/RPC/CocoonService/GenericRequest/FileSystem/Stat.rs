//! # GenericRequest::FileSystem::Stat: describe a path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: returns
//!   `{is_directory, is_file, mtime, size, type}` for `path` (object), a bare
//!   string, or the first positional URI, where `type` is `2` for a directory
//!   and `1` otherwise.
//! - `MUST` report `mtime` in milliseconds since the Unix epoch, or `0` when
//!   the time cannot be read (mechanism: `Default`).
//! - Refuses a metadata failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"fs.stat: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path`).
//! - `mtime` is `0` both for a pre-epoch timestamp and an unreadable one.
//! - Follows symlinks (`metadata`, not `symlink_metadata`).

use std::time::UNIX_EPOCH;

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

/// Describe the path named by the request.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = crate::IPC::URIComponents::FromFilePath::ToPath(
		&super::super::Parameters::Path(&Params),
	);

	match tokio::fs::metadata(&Path).await {
		Ok(Meta) => {
			let Mtime = M!(Meta.modified().ok()
				.and_then(|T| T.duration_since(UNIX_EPOCH).ok())
				.map(|D| D.as_millis() as u64)
				|> Default);

			super::Ok::Fn(
				RequestID,
				&json!({
					"is_directory": Meta.is_dir(),
					"is_file": Meta.is_file(),
					"mtime": Mtime,
					"size": Meta.len(),
					"type": match Meta.is_dir() { true => 2, false => 1 },
				}),
			)
		},

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.stat: {}", Error))
		},
	}
}
