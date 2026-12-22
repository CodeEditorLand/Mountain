//! # GenericRequest::FileSystem::ReaddirURI: list a directory by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: lists `uri`
//!   (object), a bare string, or the first positional URI as bare entry names
//!   after decoding a `file://` URI or `UriComponents` object to a native
//!   path.
//! - `MUST` decode `file://` before reading (mechanism:
//!   `FromFilePath::FromRequest`), so percent escapes and the Windows
//!   `/C:/...` drive form become a real path.
//! - Refuses a directory that cannot be opened: returns `FileSystem::Err::Fn`
//!   with code `-32000` and `"readdir: <Error>"` (mechanism: `match`).
//! - `MUST` skip entries whose name is not valid UTF-8 (mechanism: `match`).
//!
//! ## Limits
//!
//! - Returns names only, without the type record `Readdir` provides.
//! - An error after `read_dir` opens ends the listing silently at the last good
//!   entry (mechanism: `while let Ok(Some(_))`).
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::Uri`).

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

/// List a directory by URI as bare entry names.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let URI = crate::IPC::URIComponents::FromFilePath::ToPath(
		&super::super::Parameters::Uri(&Params),
	);

	match tokio::fs::read_dir(&URI).await {
		Ok(mut Entries) => {
			let mut Names:Vec<String> = Vec::new();

			while let Ok(Some(Entry)) = Entries.next_entry().await {
				match Entry.file_name().to_str() {
					Some(Name) => Names.push(Name.to_string()),

					None => {},
				}
			}

			Names.sort();

			super::Ok::Fn(RequestID, &Names)
		},

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("readdir: {}", Error))
		},
	}
}
