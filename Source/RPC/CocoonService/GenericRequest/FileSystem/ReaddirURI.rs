//! # GenericRequest::FileSystem::ReaddirURI: list a directory by URI
//!
//! ## What this is
//!
//! Lists the directory named by `uri` as bare entry names, with the `file://` scheme stripped.
//!
//! ## What it refuses
//!
//! - A substituted name: an entry whose name is not valid UTF-8 is skipped
//!   rather than replaced with a placeholder, so no listing ever names a file
//!   that does not exist.
//! - Note the shape differs from `Readdir`: this returns names only, without
//!   the type record.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.as_str())
		.or_else(|| Params.as_str())
		.unwrap_or("")
		.replace("file://", "");

	match tokio::fs::read_dir(&URI).await {
		Ok(mut Entries) => {
			let mut Names:Vec<String> = Vec::new();

			while let Ok(Some(Entry)) = Entries.next_entry().await {
				match Entry.file_name().to_str() {
					Some(Name) => Names.push(Name.to_string()),

					None => {},
				}
			}

			super::Ok::Fn(RequestID, &Names)
		},

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("readdir: {}", Error))
		},
	}
}
