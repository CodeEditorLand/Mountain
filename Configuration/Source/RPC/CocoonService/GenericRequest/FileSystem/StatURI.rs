//! # GenericRequest::FileSystem::StatURI: describe a path by URI
//!
//! ## What this is
//!
//! Returns the type, flags, size and modification time for the path named by `uri`, with the `file://` scheme stripped first.
//!
//! ## What it refuses
//!
//! - A URI handed to the filesystem: the scheme is removed before the path is used, so `file:///x` cannot become a relative path named `file:`.

use std::time::UNIX_EPOCH;

use serde_json::{Value, json};
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let URI = M!(Uri_Value(Params));

	match tokio::fs::metadata(&URI).await {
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
			super::Err::Fn(RequestID, -32000, format!("stat: {}", Error))
		},
	}
}
