//! # GenericRequest::FileSystem::Read::ReadFileURI: read a file by URI
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: reads `uri`
//!   (object), a bare string, or the first positional URI after decoding a
//!   `file://` URI or `URIComponents` object to a native path and returns its
//!   bytes as a JSON number array.
//! - A URI with a non-`file` scheme is forwarded to the extension-host provider
//!   through `Bridge::ReadFile::Fn`; an unregistered scheme returns `-32000`
//!   and `"readFile: No file system provider registered for scheme '<scheme>'"`
//!   (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - `MUST` decode `file://` before touching the filesystem (mechanism:
//!   `file::FromRequest::Fn`), so percent escapes and the Windows `/C:/...`
//!   drive form become a real path.
//! - Refuses a read failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"readFile: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `uri` defaults to `""` (mechanism: `Parameters::URI::Fn`).
//! - Applies no encoding; bytes go through `Ok::Fn` as serialised numbers.

/// Read a file by URI and return its bytes.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, true);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID, "readFile", Message,
				);
			},
		};

		return match Bridge::ReadFile::Fn(
			&Registration,

			super::super::ProviderForward::Resource::Fn(&Params, &Raw),
		)
		.await
		{
			Ok(Content) => super::super::Ok::Fn(RequestID, &Content),

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID, "readFile", Message,
				)
			},
		};
	}

	let URI = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match tokio::fs::read(&URI).await {
		Ok(Content) => super::super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("readFile: {}", Error),
			)
		},
	}
}

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
