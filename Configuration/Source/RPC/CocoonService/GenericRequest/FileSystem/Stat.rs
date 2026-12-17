//! # GenericRequest::FileSystem::Stat: describe a path
//!
//! ## What this is
//!
//! Returns the type, file and directory flags, size and modification time in
//! milliseconds for the named path.
//!
//! ## What it refuses
//!
//! - A fabricated timestamp: `mtime` falls back to 0 when the time cannot be
//!   read, rather than to the current time, so a caller can tell "unknown" from
//!   "just now".

use std::time::UNIX_EPOCH;

use serde_json::{Value, json};
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = M!(Path_Value(Params));

	match tokio::fs::metadata(Path).await {
		Ok(Meta) => {
			let Mtime = M!(
				Meta.modified()
					|> Ok
					|> Map(|T| T.duration_since(UNIX_EPOCH))
					|> Ok
					|> Map(|D| D.as_millis() as u64)
					|> Default
			);

			super::Ok::Fn(
				RequestID,
				&json!({
					"type": match Meta.is_dir() { true => 2, false => 1 },
					"is_file": Meta.is_file(),
					"is_directory": Meta.is_dir(),
					"size": Meta.len(),
					"mtime": Mtime,
				}),
			)
		},

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.stat: {}", Error))
		},
	}
}
