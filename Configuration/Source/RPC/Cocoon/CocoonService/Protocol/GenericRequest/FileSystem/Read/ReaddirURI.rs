//! # GenericRequest::FileSystem::Read::ReaddirURI: list a directory by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: lists `uri`
//!   (object), a bare string, or the first positional URI as bare entry names
//!   after decoding a `file://` URI or `URIComponents` object to a native
//!   path.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::ReadDirectory::Fn` and returned as sorted names; an
//!   unregistered scheme returns `-32000` and `"readdir: No file system
//!   provider registered for scheme '<scheme>'"` (mechanism:
//!   `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - `MUST` decode `file://` before reading (mechanism:
//!   `file::FromRequest::Fn`), so percent escapes and the Windows `/C:/...`
//!   drive form become a real path.
//! - Refuses a directory that cannot be opened: returns `FileSystem::Err::Fn`
//!   with code `-32000` and `"readdir: <Error>"` (mechanism: `match`).
//! - `MUST` skip entries whose name is not valid UTF-8 (mechanism: `match`).
//!
//! ## Limits
//!
//! - Returns names only, without the type record `Readdir` provides.
//! - An error after `read_dir` opens ends the listing silently at the last good
//!   entry (mechanism: `while let Ok(Some(_))`).
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::URI::Fn`).

/// List a directory by URI as bare entry names.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, true);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID, "readdir", Message,
				);
			},
		};

		return match Bridge::ReadDirectory::Fn(
			&Registration,

			super::super::ProviderForward::Resource::Fn(&Params, &Raw),
		)
		.await
		{
			Ok(Entries) => {
				let mut Names:Vec<String> =
					Entries.into_iter().map(|(Name, _)| Name).collect();

				Names.sort();

				super::super::Ok::Fn(RequestID, &Names)
			},

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID, "readdir", Message,
				)
			},
		};
	}

	let URI = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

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

			super::super::Ok::Fn(RequestID, &Names)
		},

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("readdir: {}", Error),
			)
		},
	}
}

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
